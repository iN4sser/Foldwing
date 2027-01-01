//! The pictures of people and companies. No service for pictures is asked, as it would learn who writes to the person:
//! - the person's own picture comes from their own account at Google or Microsoft,
//! - a colleague's from the company's Microsoft 365, which carries the email anyway,
//! - a company's sign from the company itself: its entry for mail signs (BIMI) or its website, once a month.
use crate::{Engine, discover, graph, letter::Mail, net, now, sort::re, store::{Res, oops}};
use foldwing_shared::*;
use std::sync::Arc;

pub type Picture = (String, Vec<u8>);
const DAY: i64 = 86400;

/// What kind of picture it is, by its first bytes. Servers often name it wrongly.
pub fn kind(b: &[u8]) -> Option<&'static str> {
    let start = String::from_utf8_lossy(&b[..b.len().min(600)]).to_lowercase();
    match b {
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0xff, 0xd8, 0xff, ..] => Some("image/jpeg"),
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        [0, 0, 1, 0, ..] => Some("image/x-icon"),
        // Shown only inside an <img>, where it cannot run anything or load more.
        _ if start.contains("<svg") && !start.contains("<html") => Some("image/svg+xml"),
        _ => None,
    }
}
/// Addresses here belong to people, not to the company behind the domain.
fn for_everyone(domain: &str) -> bool {
    const ALL: &[&str] = &["aol", "fastmail", "gmail", "gmx", "googlemail", "hotmail", "icloud", "live", "mac", "mail", "me", "msn", "outlook", "pm", "proton", "protonmail", "qq", "tutanota", "web", "yahoo", "yandex", "ymail", "zoho", "libero", "orange", "free", "t-online", "uol", "bol", "terra", "virgilio", "laposte", "sfr", "wanadoo", "163", "126"];
    ALL.contains(&domain.split('.').next().unwrap_or(""))
}
fn domain(addr: &str) -> String {
    addr.rsplit('@').next().unwrap_or("").to_lowercase()
}
/// The pictures a website names for itself, the best first.
fn named(page: &str, at: &url::Url) -> Vec<url::Url> {
    let mut all: Vec<(u32, url::Url)> = re!(r"(?is)<link\b[^>]*>")
        .find_iter(page)
        .filter_map(|t| {
            let get = |n: &str| re!(r#"(?is)\s([a-z]+)\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]+))"#).captures_iter(t.as_str()).find(|c| c[1].eq_ignore_ascii_case(n)).and_then(|c| c.get(2).or(c.get(3)).or(c.get(4))).map(|v| v.as_str().replace("&amp;", "&"));
            let rel = get("rel")?.to_lowercase();
            let touch = rel.contains("apple-touch-icon");
            if !touch && !rel.split_whitespace().any(|r| r == "icon") {
                return None;
            }
            let href = get("href").filter(|h| !h.starts_with("data:"))?;
            let size = get("sizes").and_then(|s| s.to_lowercase().split_whitespace().filter_map(|s| s.split('x').next()?.parse().ok()).max());
            let size = size.unwrap_or(if touch { 180 } else if href.contains(".svg") { 150 } else { 16 });
            Some((size.min(200), at.join(&href).ok()?))
        })
        .collect();
    all.sort_by_key(|i| std::cmp::Reverse(i.0));
    all.into_iter().map(|i| i.1).take(3).collect()
}
async fn sign(domain: &str) -> Res<Option<Picture>> {
    let good = |b: Vec<u8>| kind(&b).map(|k| (k.to_string(), b));
    if let Some(u) = discover::mail_sign(domain).await.and_then(|u| url::Url::parse(&u).ok())
        && let Ok((_, b)) = net::small(u, 1 << 20).await
        && let Some(p) = good(b)
    {
        return Ok(Some(p));
    }
    let mut reached = false;
    let mut all = vec![];
    for home in [format!("https://{domain}/"), format!("https://www.{domain}/")] {
        let Ok(u) = url::Url::parse(&home) else { continue };
        let Ok((at, page)) = net::small(u, 2 << 20).await else { continue };
        reached = true;
        all = named(&String::from_utf8_lossy(&page), &at);
        all.extend(["/apple-touch-icon.png", "/favicon.ico"].iter().filter_map(|p| at.join(p).ok()));
        break;
    }
    if !reached {
        // Some websites turn programs away but still hand out their sign.
        all.extend(url::Url::parse(&format!("https://{domain}/favicon.ico")));
    }
    for u in all {
        if let Ok((_, b)) = net::small(u, 1 << 20).await {
            reached = true;
            if let Some(p) = good(b) {
                return Ok(Some(p));
            }
        }
    }
    if reached { Ok(None) } else { Err("offline".into()) }
}
impl Engine {
    /// From the store, or from `get` when it is missing or old.
    async fn face_or(&self, key: String, get: impl Future<Output = Res<Option<Picture>>>) -> Res<Picture> {
        let one = self.drawing.lock().unwrap().entry(key.clone()).or_default().clone();
        // Ten emails of one sender ask at the same time, and one answer is enough.
        let _one = one.lock().await;
        let old: Option<(String, Vec<u8>, i64)> = self.db().one("SELECT mime, data, due FROM faces WHERE key = ?1", [&key], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?;
        let fresh = old.as_ref().is_some_and(|o| o.2 > now());
        let (mime, data) = if fresh {
            old.map(|o| (o.0, o.1)).unwrap_or_default()
        } else {
            let (p, days) = match get.await {
                Ok(Some(p)) => (p, 30 * DAY),
                Ok(None) => (Picture::default(), 3 * DAY),
                Err(_) => (old.map(|o| (o.0, o.1)).unwrap_or_default(), 3600),
            };
            self.db().run("INSERT OR REPLACE INTO faces(key, mime, data, due) VALUES (?1, ?2, ?3, ?4)", rusqlite::params![key, p.0, p.1, now() + days])?;
            p
        };
        if data.is_empty() { Err("no-file".into()) } else { Ok((mime, data)) }
    }
    /// The picture of one of the person's own accounts.
    pub(crate) async fn own_face(&self, id: i64) -> Res<Picture> {
        let a = self.db().account(id)?;
        let get = async {
            let b = match a.kind {
                Kind::Microsoft => graph::Graph::new(self, &a).photo(None).await?,
                Kind::Google => {
                    let t = self.secret(&a).await?;
                    let v: serde_json::Value = net::HTTP.get("https://www.googleapis.com/oauth2/v2/userinfo").bearer_auth(t).send().await.and_then(|r| r.error_for_status()).map_err(|_| "offline")?.json().await.map_err(oops)?;
                    match v["picture"].as_str().and_then(|u| url::Url::parse(u).ok()) {
                        Some(u) => Some(net::small(u, 1 << 20).await?.1),
                        None => None,
                    }
                }
                Kind::Password => None,
            };
            Ok(b.and_then(|b| kind(&b).map(|k| (k.to_string(), b))))
        };
        self.face_or(format!("own {} {}", a.id, a.email.to_lowercase()), get).await
    }
    /// The picture of a person by address, as far as the person's own accounts know it.
    pub(crate) async fn face_of(&self, addr: &str) -> Res<Picture> {
        let (addr, all) = (addr.to_lowercase(), self.db().accounts()?);
        if let Some(a) = all.iter().find(|a| a.email.eq_ignore_ascii_case(&addr)) {
            return self.own_face(a.id).await;
        }
        let d = domain(&addr);
        let a = all.iter().find(|a| a.kind == Kind::Microsoft && a.owner.is_none() && domain(&a.email) == d && !for_everyone(&d)).ok_or("no-file")?;
        let get = async { Ok(graph::Graph::new(self, a).photo(Some(&addr)).await?.and_then(|b| kind(&b).map(|k| (k.to_string(), b)))) };
        self.face_or(format!("who {addr}"), get).await
    }
    /// The picture beside an email.
    pub(crate) async fn face(self: &Arc<Self>, letter: i64) -> Res<Picture> {
        let (account, addr, mine, role): (i64, String, bool, i64) = self.db().one("SELECT m.account, m.addr, m.mine, f.role FROM messages m JOIN folders f ON f.id = m.folder WHERE m.id = ?1", [letter], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?.ok_or("no-file")?;
        if mine {
            return self.own_face(account).await;
        }
        // A forged sender must not get a face that makes it look real.
        let raw = self.db().raw_of(letter)?.ok_or("no-file")?;
        if Mail::read(&raw).forged || Role::EVERY[role as usize & 7] == Role::Junk {
            return Err("no-file".into());
        }
        drop(raw);
        if let Ok(p) = self.face_of(&addr).await {
            return Ok(p);
        }
        let d = domain(&addr);
        let home = psl::domain_str(&d).ok_or("no-file")?.to_string();
        let ours = self.db().accounts()?.iter().any(|a| domain(&a.email) == d);
        if !self.db().settings().faces || ours || for_everyone(&home) {
            return Err("no-file".into());
        }
        let get = async {
            let _few = self.few.acquire().await.map_err(oops)?;
            sign(&home).await
        };
        self.face_or(format!("sign {home}"), get).await
    }
}
#[test]
fn websites_name_their_signs() {
    let at = url::Url::parse("https://shop.example/home/").unwrap();
    let all = named(r#"<link rel="stylesheet" href="a.css"><link rel="mask-icon" href="m.svg"><LINK REL='shortcut icon' HREF='/f.ico'><link rel=icon sizes="32x32 96x96" href="i.png?a=1&amp;b=2"><link href="//cdn.example/t.png" rel="apple-touch-icon"><link rel="icon" href="data:image/png;base64,AA">"#, &at);
    assert_eq!(all.iter().map(|u| u.as_str()).collect::<Vec<_>>(), ["https://cdn.example/t.png", "https://shop.example/home/i.png?a=1&b=2", "https://shop.example/f.ico"]);
    assert_eq!(kind(b"<?xml version='1.0'?><svg xmlns=''/>"), Some("image/svg+xml"));
    assert_eq!(kind(b"<!doctype html><html><svg/></html>"), None);
    assert!(for_everyone("yahoo.co.uk") && !for_everyone("github.com"));
    assert_eq!(psl::domain_str("news.mail.shop.co.uk"), Some("shop.co.uk"));
}
