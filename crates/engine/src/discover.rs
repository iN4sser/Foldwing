//! Finds the servers of an email address, so that nobody has to look them up.
use crate::{net::{self, HTTP}, sort::re, store::Res};
use foldwing_shared::{Found, Kind, Security, Server};
use hickory_resolver::proto::rr::{RData, RecordType};
use std::time::Duration;

fn tls(host: &str, port: u16) -> Server {
    Server { host: host.into(), port, security: Security::Tls }
}
fn start(host: &str, port: u16) -> Server {
    Server { host: host.into(), port, security: Security::StartTls }
}
/// The big providers, known without asking anyone.
fn known(domain: &str) -> Option<Found> {
    let f = |imap, smtp, help: &str| Found { imap, smtp, help: help.into(), ..Default::default() };
    Some(match domain {
        "gmail.com" | "googlemail.com" => google(),
        "outlook.com" | "hotmail.com" | "live.com" | "msn.com" | "outlook.sa" | "outlook.es" | "outlook.fr" | "outlook.de" | "outlook.it" | "outlook.pt" | "hotmail.es" | "hotmail.fr" | "hotmail.de" | "hotmail.it" | "hotmail.co.uk" | "live.fr" | "live.it" => microsoft(),
        "icloud.com" | "me.com" | "mac.com" => f(tls("imap.mail.me.com", 993), start("smtp.mail.me.com", 587), "https://support.apple.com/102654"),
        "aol.com" => f(tls("imap.aol.com", 993), tls("smtp.aol.com", 465), "https://login.aol.com/account/security"),
        "gmx.de" | "gmx.net" | "gmx.at" | "gmx.ch" => f(tls("imap.gmx.net", 993), tls("mail.gmx.net", 465), ""),
        "web.de" => f(tls("imap.web.de", 993), start("smtp.web.de", 587), ""),
        "zoho.com" | "zohomail.com" => f(tls("imap.zoho.com", 993), tls("smtp.zoho.com", 465), "https://accounts.zoho.com/home#security/app_password"),
        "fastmail.com" | "fastmail.fm" => f(tls("imap.fastmail.com", 993), tls("smtp.fastmail.com", 465), "https://app.fastmail.com/settings/security/apps"),
        d if d == "ymail.com" || d == "rocketmail.com" || d.starts_with("yahoo.") => f(tls("imap.mail.yahoo.com", 993), tls("smtp.mail.yahoo.com", 465), "https://login.yahoo.com/account/security"),
        _ => return None,
    })
}
pub fn google() -> Found {
    Found { kind: Kind::Google, imap: tls("imap.gmail.com", 993), smtp: tls("smtp.gmail.com", 465), help: "https://myaccount.google.com/apppasswords".into(), ..Default::default() }
}
fn microsoft() -> Found {
    Found { kind: Kind::Microsoft, imap: tls("outlook.office365.com", 993), smtp: start("smtp.office365.com", 587), ..Default::default() }
}
pub async fn discover(email: &str) -> Res<Found> {
    let email = email.trim();
    let (_, domain) = email.rsplit_once('@').filter(|(n, d)| !n.is_empty() && d.contains('.')).ok_or("bad-address")?;
    let domain = idna::domain_to_ascii(&domain.to_lowercase()).map_err(|_| "bad-address")?;
    let mut f = find(&domain).await;
    f.user = fill(if f.user.is_empty() { "%EMAILADDRESS%" } else { &f.user }, email, &domain);
    f.imap.host = fill(&f.imap.host, email, &domain);
    f.smtp.host = fill(&f.smtp.host, email, &domain);
    Ok(f)
}
fn fill(s: &str, email: &str, domain: &str) -> String {
    s.replace("%EMAILADDRESS%", email).replace("%EMAILLOCALPART%", email.split('@').next().unwrap_or("")).replace("%EMAILDOMAIN%", domain)
}
async fn find(domain: &str) -> Found {
    if let Some(f) = known(domain) {
        return f;
    }
    // Who receives the mail of this domain says more than its name.
    let mx = records(domain, RecordType::MX).await;
    let has = |s: &str| mx.iter().any(|m| m.ends_with(s));
    if has(".google.com") || has(".googlemail.com") {
        return google();
    }
    if has(".protection.outlook.com") || has(".mx.microsoft") {
        return microsoft();
    }
    if let Some(m) = mx.iter().find(|m| m.contains(".zoho.")) {
        let end = m.rsplit("zoho.").next().unwrap_or("com");
        return Found { imap: tls(&format!("imappro.zoho.{end}"), 993), smtp: tls(&format!("smtppro.zoho.{end}"), 465), help: format!("https://accounts.zoho.{end}/home#security/app_password"), ..Default::default() };
    }
    if has(".hostinger.com") {
        return Found { imap: tls("imap.hostinger.com", 993), smtp: tls("smtp.hostinger.com", 465), ..Default::default() };
    }
    // The domain's own answer first, then Thunderbird's public list. Both hear the domain, never the address.
    for u in [format!("https://autoconfig.{domain}/mail/config-v1.1.xml"), format!("https://{domain}/.well-known/autoconfig/mail/config-v1.1.xml"), format!("https://autoconfig.thunderbird.net/v1.1/{domain}")] {
        if let Ok(Ok(r)) = tokio::time::timeout(Duration::from_secs(6), HTTP.get(u).send()).await
            && r.status().is_success()
            && let Ok(t) = r.text().await
            && let Some(f) = read(&t)
        {
            return f;
        }
    }
    // RFC 6186
    let (imap, smtp) = (srv(&format!("_imaps._tcp.{domain}")).await, srv(&format!("_submissions._tcp.{domain}")).await);
    if let (Some(i), Some(s)) = (imap, smtp) {
        return Found { imap: tls(&i.0, i.1), smtp: tls(&s.0, s.1), ..Default::default() };
    }
    // cPanel and most hosts use one of these names.
    let mut names = vec![format!("mail.{domain}"), format!("imap.{domain}"), domain.to_string()];
    names.extend(mx.iter().take(1).cloned());
    for n in names {
        if let Ok(Ok(_)) = tokio::time::timeout(Duration::from_secs(6), net::imap(&tls(&n, 993))).await {
            let smtp = n.replacen("imap.", "smtp.", 1);
            return Found { imap: tls(&n, 993), smtp: tls(&smtp, 465), guess: true, ..Default::default() };
        }
    }
    Found { imap: tls(&format!("mail.{domain}"), 993), smtp: tls(&format!("mail.{domain}"), 465), guess: true, ..Default::default() }
}
async fn lookup(name: &str, kind: RecordType) -> Vec<RData> {
    let Ok(b) = hickory_resolver::TokioResolver::builder_tokio() else { return vec![] };
    let Ok(r) = b.build() else { return vec![] };
    match tokio::time::timeout(Duration::from_secs(6), r.lookup(format!("{name}."), kind)).await {
        Ok(Ok(l)) => l.answers().iter().map(|r| r.data.clone()).collect(),
        _ => vec![],
    }
}
async fn records(name: &str, kind: RecordType) -> Vec<String> {
    let mut all: Vec<(u16, String)> = lookup(name, kind).await.into_iter().filter_map(|d| if let RData::MX(m) = d { Some((m.preference, m.exchange.to_string().trim_end_matches('.').to_lowercase())) } else { None }).collect();
    all.sort();
    all.into_iter().map(|m| m.1).collect()
}
/// Where a company keeps its sign for mail apps (BIMI).
pub async fn mail_sign(domain: &str) -> Option<String> {
    lookup(&format!("default._bimi.{domain}"), RecordType::TXT).await.into_iter().find_map(|d| {
        let RData::TXT(t) = d else { return None };
        let t: String = t.txt_data.iter().map(|p| String::from_utf8_lossy(p).into_owned()).collect();
        let (mut parts, v) = (t.split(';').filter_map(|p| p.split_once('=')).map(|(k, v)| (k.trim(), v.trim())), t.trim().starts_with("v=BIMI1"));
        parts.find(|p| v && p.0 == "l" && p.1.starts_with("https://")).map(|p| p.1.to_string())
    })
}
async fn srv(name: &str) -> Option<(String, u16)> {
    lookup(name, RecordType::SRV).await.into_iter().find_map(|d| if let RData::SRV(s) = d { Some((s.target.to_string().trim_end_matches('.').to_string(), s.port)) } else { None }).filter(|s| !s.0.is_empty())
}
/// The config file format of Mozilla, which many providers publish.
fn read(xml: &str) -> Option<Found> {
    let get = |b: &str, t: &str| Some(b.split(&format!("<{t}>")).nth(1)?.split('<').next()?.trim().to_string());
    let server = |tag: &str, kind: &str| -> Option<(Server, String)> {
        let all: Vec<(Server, String)> = xml
            .split(&format!("<{tag}"))
            .skip(1)
            .filter(|b| re!(r#"^\s[^>]*type=["'](\w+)["']"#).captures(b).is_some_and(|c| &c[1] == kind))
            .filter_map(|b| {
                let b = b.split(&format!("</{tag}>")).next()?;
                let security = match get(b, "socketType")?.as_str() {
                    "SSL" => Security::Tls,
                    "STARTTLS" => Security::StartTls,
                    _ => return None,
                };
                Some((Server { host: get(b, "hostname")?, port: get(b, "port")?.parse().ok()?, security }, get(b, "username").unwrap_or_default()))
            })
            .collect();
        all.iter().find(|s| s.0.security == Security::Tls).or(all.first()).cloned()
    };
    let (imap, user) = server("incomingServer", "imap")?;
    let (smtp, _) = server("outgoingServer", "smtp")?;
    Some(Found { imap, smtp, user, ..Default::default() })
}
#[test]
fn reads_provider_files() {
    let f = read(r#"<incomingServer type="pop3"><hostname>p.x.com</hostname><port>995</port><socketType>SSL</socketType></incomingServer><incomingServer type="imap"><hostname>imap.%EMAILDOMAIN%</hostname><port>993</port><socketType>SSL</socketType><username>%EMAILLOCALPART%</username></incomingServer><outgoingServer type="smtp"><hostname>s.x.com</hostname><port>587</port><socketType>STARTTLS</socketType></outgoingServer>"#).unwrap();
    assert_eq!((f.imap.port, f.smtp.security, f.user.as_str()), (993, Security::StartTls, "%EMAILLOCALPART%"));
    assert_eq!(fill(&f.imap.host, "a@b.com", "b.com"), "imap.b.com");
}
