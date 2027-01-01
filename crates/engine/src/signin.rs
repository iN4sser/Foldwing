//! Signing in on Google's and Microsoft's own pages, in the person's browser (OAuth 2 with PKCE).
//! Foldwing never sees the password, and every sign-in makes its own one-time proof.
use crate::{net::HTTP, store::{Res, oops}};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use foldwing_shared::{Kind, Settings};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::time::Duration;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// The public names under which Foldwing is registered with Google and Microsoft.
/// They are sent openly in the address of every sign-in page, so they are not secrets. Never put a client secret here.
const GOOGLE: &str = "549028503064-5c7h1rqend96hdf8ui9u1bumov92g1ni.apps.googleusercontent.com";
const MICROSOFT: &str = "d8f3ee55-1264-412d-ba5b-e798191fa28e";
/// Google alone also wants the "client secret" of the registration. It opens nobody's mail, and Google knows that an
/// installed app can't hide it. The release build gets it from the settings of the repository, so it is never in the code.
/// A build without it has no Google sign-in, and Gmail then takes an app password.
const GOOGLE_SECRET: &str = match option_env!("GOOGLE_CLIENT_SECRET") {
    Some(s) => s,
    None => "",
};

pub struct Service {
    pub id: String,
    pub page: String,
    pub token: String,
    pub scope: &'static str,
    /// Empty when the service needs none.
    secret: &'static str,
    extra: &'static str,
    host: &'static str,
}
pub fn service(kind: Kind, s: &Settings) -> Res<Service> {
    #[allow(unused_mut)]
    let mut s = match kind {
        Kind::Google => Service {
            id: if GOOGLE_SECRET.trim().is_empty() { String::new() } else { GOOGLE.into() },
            page: "https://accounts.google.com/o/oauth2/v2/auth".into(),
            token: "https://oauth2.googleapis.com/token".into(),
            scope: "https://mail.google.com/ email",
            secret: GOOGLE_SECRET,
            extra: "&access_type=offline&prompt=consent",
            host: "127.0.0.1",
        },
        Kind::Microsoft => Service {
            id: if s.microsoft_id.trim().is_empty() { MICROSOFT.into() } else { s.microsoft_id.trim().into() },
            page: "https://login.microsoftonline.com/common/oauth2/v2.0/authorize".into(),
            token: "https://login.microsoftonline.com/common/oauth2/v2.0/token".into(),
            scope: "offline_access User.Read Mail.ReadWrite Mail.Send Mail.ReadWrite.Shared Mail.Send.Shared MailboxSettings.ReadWrite User.ReadBasic.All",
            secret: "",
            extra: "&prompt=select_account",
            host: "localhost",
        },
        Kind::Password => return Err("unknown".into()),
    };
    // Only the tests change where the sign-in goes.
    #[cfg(debug_assertions)]
    if let Ok(b) = std::env::var("FOLDWING_TEST_GRAPH") {
        (s.page, s.token) = (format!("{b}/authorize"), format!("{b}/token"));
    }
    if s.id.is_empty() { Err("no-registration".into()) } else { Ok(s) }
}
#[derive(Deserialize, Default)]
pub struct Tokens {
    #[serde(default)]
    pub access_token: String,
    #[serde(default)]
    pub refresh_token: String,
    #[serde(default)]
    pub expires_in: u64,
    #[serde(default)]
    pub id_token: String,
    #[serde(default)]
    error: String,
    #[serde(default)]
    error_description: String,
}
fn random() -> String {
    let mut b = [0u8; 32];
    getrandom::fill(&mut b).expect("the system has random numbers");
    B64.encode(b)
}
/// Opens the sign-in page through `open` and waits for the person to come back.
pub async fn sign_in(s: &Service, email: &str, open: impl FnOnce(String), done: &str) -> Res<Tokens> {
    let server = TcpListener::bind("127.0.0.1:0").await.map_err(oops)?;
    let port = server.local_addr().map_err(oops)?.port();
    // "localhost" can mean either address, depending on the system.
    let second = TcpListener::bind(format!("[::1]:{port}")).await.ok();
    let back = format!("http://{}:{port}", s.host);
    let (proof, state) = (random(), random());
    let enc = |v: &str| url::form_urlencoded::byte_serialize(v.as_bytes()).collect::<String>();
    open(format!(
        "{}?response_type=code&client_id={}&redirect_uri={}&scope={}&state={state}&code_challenge={}&code_challenge_method=S256&login_hint={}{}",
        s.page,
        enc(&s.id),
        enc(&back),
        enc(s.scope),
        B64.encode(Sha256::digest(&proof)),
        enc(email),
        s.extra
    ));
    let code = tokio::time::timeout(Duration::from_secs(600), answer(&server, second.as_ref(), &state, done)).await.map_err(|_| "cancelled")??;
    token(s, &[("grant_type", "authorization_code"), ("code", &code), ("redirect_uri", &back), ("code_verifier", &proof)]).await
}
async fn answer(a: &TcpListener, b: Option<&TcpListener>, state: &str, done: &str) -> Res<String> {
    loop {
        let other = async {
            match b {
                Some(b) => b.accept().await,
                None => std::future::pending().await,
            }
        };
        let (mut c, _) = tokio::select! { r = a.accept() => r, r = other => r }.map_err(oops)?;
        let mut buf = vec![0u8; 16384];
        let mut n = 0;
        while n < buf.len() && !buf[..n].windows(4).any(|w| w == b"\r\n\r\n") {
            match tokio::time::timeout(Duration::from_secs(5), c.read(&mut buf[n..])).await {
                Ok(Ok(k)) if k > 0 => n += k,
                _ => break,
            }
        }
        let text = String::from_utf8_lossy(&buf[..n]);
        let path = text.split(' ').nth(1).unwrap_or("/");
        let Ok(u) = url::Url::parse(&format!("http://localhost{path}")) else { continue };
        let get = |k: &str| u.query_pairs().find(|p| p.0 == k).map(|p| p.1.into_owned());
        // Browsers also ask for an icon, and other programs could knock here.
        let ours = get("state").as_deref() == Some(state);
        let page = if ours { done } else { "" };
        let head = if ours { "200 OK" } else { "404 Not Found" };
        let _ = c.write_all(format!("HTTP/1.1 {head}\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n{page}", page.len()).as_bytes()).await;
        let _ = c.shutdown().await;
        if !ours {
            continue;
        }
        if let Some(code) = get("code") {
            return Ok(code);
        }
        let e = get("error").unwrap_or_default();
        let more = get("error_description").unwrap_or_default();
        log::warn!("sign-in: {e}");
        return Err(reason(&e, &more).into());
    }
}
/// Microsoft explains a refusal only in the description.
fn reason(error: &str, more: &str) -> &'static str {
    if more.contains("AADSTS90094") || more.contains("AADSTS65001") || more.contains("AADSTS900941") || error == "admin_policy_enforced" {
        "needs-admin"
    } else if error == "access_denied" {
        "cancelled"
    } else if matches!(error, "invalid_grant" | "interaction_required" | "login_required") {
        "sign-in"
    } else {
        "sign-in-failed"
    }
}
/// Adds who is asking.
fn introduce<'a>(s: &'a Service, form: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
    let mut form = form.to_vec();
    form.push(("client_id", &s.id));
    if !s.secret.trim().is_empty() {
        form.push(("client_secret", s.secret.trim()));
    }
    form
}
async fn token(s: &Service, form: &[(&str, &str)]) -> Res<Tokens> {
    let t: Tokens = HTTP.post(&s.token).form(&introduce(s, form)).send().await.map_err(|_| "offline")?.json().await.map_err(oops)?;
    if t.access_token.is_empty() {
        log::warn!("sign-in: {}", t.error);
        return Err(reason(&t.error, &t.error_description).into());
    }
    Ok(t)
}
pub async fn refresh(s: &Service, old: &str) -> Res<Tokens> {
    token(s, &[("grant_type", "refresh_token"), ("refresh_token", old)]).await
}
/// The address inside Google's answer. It came straight from Google, so its signature needs no check.
pub fn email(id_token: &str) -> Option<String> {
    let part = B64.decode(id_token.split('.').nth(1)?).ok()?;
    serde_json::from_slice::<serde_json::Value>(&part).ok()?["email"].as_str().map(String::from)
}
#[test]
fn only_google_gets_its_secret() {
    let s = Settings::default();
    let m = service(Kind::Microsoft, &s).unwrap();
    assert!(introduce(&m, &[]).iter().all(|f| f.0 != "client_secret"));
    let g = Service { secret: "made up\n", ..m };
    assert!(introduce(&g, &[]).contains(&("client_secret", "made up")));
    // Without the secret in the build there is no Google sign-in to offer.
    assert_eq!(service(Kind::Google, &s).is_ok(), !GOOGLE_SECRET.trim().is_empty());
}
