//! Connections. Certificates are checked against the system's own list, so company certificates work.
use crate::store::{Res, oops};
use foldwing_shared::{Security, Server};
use rustls_platform_verifier::ConfigVerifierExt;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::sync::{Arc, LazyLock};
use std::task::{Context, Poll};
use std::time::Duration;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWrite, AsyncWriteExt, BufReader, ReadBuf};
use tokio::net::TcpStream;
use tokio_rustls::{TlsConnector, client::TlsStream, rustls};

/// Call once at the start.
#[allow(deprecated)] // The newer choice needs a C build that is hard on some systems.
pub fn begin() {
    let _ = rustls::crypto::ring::default_provider().install_default();
}
#[derive(Debug)]
pub enum Wire {
    Safe(Box<TlsStream<TcpStream>>),
    Plain(TcpStream),
}
macro_rules! either {
    ($s:expr, $w:ident => $e:expr) => {
        match $s.get_mut() {
            Wire::Safe($w) => $e,
            Wire::Plain($w) => $e,
        }
    };
}
impl AsyncRead for Wire {
    fn poll_read(self: Pin<&mut Self>, c: &mut Context<'_>, b: &mut ReadBuf<'_>) -> Poll<std::io::Result<()>> {
        either!(self, w => Pin::new(w).poll_read(c, b))
    }
}
impl AsyncWrite for Wire {
    fn poll_write(self: Pin<&mut Self>, c: &mut Context<'_>, b: &[u8]) -> Poll<std::io::Result<usize>> {
        either!(self, w => Pin::new(w).poll_write(c, b))
    }
    fn poll_flush(self: Pin<&mut Self>, c: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        either!(self, w => Pin::new(w).poll_flush(c))
    }
    fn poll_shutdown(self: Pin<&mut Self>, c: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        either!(self, w => Pin::new(w).poll_shutdown(c))
    }
}
/// Unprotected connections are only for a mail bridge or a test on this very computer.
pub fn allowed(s: &Server) -> Res<()> {
    let here = matches!(s.host.as_str(), "localhost" | "127.0.0.1" | "::1");
    if s.security == Security::Plain && !here { Err("not-safe".into()) } else { Ok(()) }
}
pub async fn imap(s: &Server) -> Res<Wire> {
    allowed(s)?;
    let tcp = tokio::time::timeout(Duration::from_secs(20), TcpStream::connect((s.host.as_str(), s.port))).await.map_err(|_| "offline")?.map_err(|e| {
        log::info!("{}: {e}", s.host);
        "offline"
    })?;
    let _ = tcp.set_nodelay(true);
    let tcp = match s.security {
        Security::Plain => return Ok(Wire::Plain(tcp)),
        Security::Tls => tcp,
        Security::StartTls => {
            let mut b = BufReader::new(tcp);
            let mut line = String::new();
            b.read_line(&mut line).await.map_err(oops)?;
            b.write_all(b"a STARTTLS\r\n").await.map_err(oops)?;
            loop {
                line.clear();
                if b.read_line(&mut line).await.map_err(oops)? == 0 || line.starts_with("a NO") || line.starts_with("a BAD") {
                    return Err("not-safe".into());
                }
                if line.starts_with("a OK") {
                    break;
                }
            }
            // Anything sent along before the protection began could be forged.
            if !b.buffer().is_empty() {
                return Err("not-safe".into());
            }
            b.into_inner()
        }
    };
    let name = rustls::pki_types::ServerName::try_from(s.host.clone()).map_err(|_| "offline")?;
    let config = rustls::ClientConfig::with_platform_verifier().map_err(oops)?;
    let t = TlsConnector::from(Arc::new(config)).connect(name, tcp);
    let t = tokio::time::timeout(Duration::from_secs(20), t).await.map_err(|_| "offline")?.map_err(|e| {
        log::warn!("{}: {e}", s.host);
        if e.to_string().contains("certificate") { "certificate" } else { "offline" }
    })?;
    Ok(Wire::Safe(Box::new(t)))
}

/// For services we trust: sign-in, Microsoft Graph, settings of mail providers.
pub static HTTP: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder().user_agent("Foldwing").timeout(Duration::from_secs(60)).connect_timeout(Duration::from_secs(15)).https_only(!cfg!(debug_assertions)).build().expect("a web client")
});
/// For addresses that come out of an email. They must not reach devices in the person's own network.
static OUTSIDE: LazyLock<reqwest::Client> = LazyLock::new(|| {
    reqwest::Client::builder()
        .user_agent("Mozilla/5.0")
        .referer(false)
        .timeout(Duration::from_secs(20))
        .dns_resolver(Public)
        .redirect(reqwest::redirect::Policy::custom(|a| if a.previous().len() > 5 || !outside(a.url()) { a.stop() } else { a.follow() }))
        .build()
        .expect("a web client")
});
struct Public;
impl reqwest::dns::Resolve for Public {
    fn resolve(&self, name: reqwest::dns::Name) -> reqwest::dns::Resolving {
        Box::pin(async move {
            let found: Vec<SocketAddr> = tokio::net::lookup_host((name.as_str(), 0)).await?.filter(|a| public(a.ip())).collect();
            if found.is_empty() {
                return Err("not a public address".into());
            }
            Ok(Box::new(found.into_iter()) as reqwest::dns::Addrs)
        })
    }
}
fn public(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(a) => {
            let o = a.octets();
            !(a.is_private() || a.is_loopback() || a.is_link_local() || a.is_unspecified() || a.is_broadcast() || a.is_multicast() || o[0] == 0 || (o[0] == 100 && (64..128).contains(&o[1])))
        }
        IpAddr::V6(a) => !(a.is_loopback() || a.is_unspecified() || a.is_multicast() || (a.segments()[0] & 0xfe00) == 0xfc00 || (a.segments()[0] & 0xffc0) == 0xfe80),
    }
}
fn outside(u: &url::Url) -> bool {
    matches!(u.scheme(), "http" | "https")
        && match u.host() {
            Some(url::Host::Domain(_)) => true,
            Some(url::Host::Ipv4(a)) => public(a.into()),
            Some(url::Host::Ipv6(a)) => public(a.into()),
            None => false,
        }
}
pub async fn picture(address: &str) -> Res<(String, Vec<u8>)> {
    let u = url::Url::parse(address).map_err(|_| "no-file")?;
    if !outside(&u) {
        return Err("no-file".into());
    }
    let mut r = OUTSIDE.get(u).send().await.and_then(|r| r.error_for_status()).map_err(|_| "no-file")?;
    let mime = r.headers().get("content-type").and_then(|c| c.to_str().ok()).unwrap_or("").split(';').next().unwrap_or("").trim().to_lowercase();
    if !mime.starts_with("image/") {
        return Err("no-file".into());
    }
    let mut all = vec![];
    while let Some(c) = r.chunk().await.map_err(|_| "no-file")? {
        all.extend_from_slice(&c);
        if all.len() > 12 << 20 {
            return Err("no-file".into());
        }
    }
    Ok((mime, all))
}
/// A small file from a website, and the address it came from in the end.
pub async fn small(u: url::Url, most: usize) -> Res<(url::Url, Vec<u8>)> {
    if !outside(&u) || u.scheme() != "https" {
        return Err("no-file".into());
    }
    let mut r = OUTSIDE.get(u).timeout(Duration::from_secs(8)).send().await.and_then(|r| r.error_for_status()).map_err(|_| "offline")?;
    let at = r.url().clone();
    let mut all = vec![];
    while let Some(c) = r.chunk().await.map_err(|_| "offline")? {
        all.extend_from_slice(&c);
        if all.len() > most {
            return Err("no-file".into());
        }
    }
    Ok((at, all))
}
/// The one-click unsubscribe of RFC 8058.
pub async fn unsubscribe(address: &str) -> Res<()> {
    let u = url::Url::parse(address).map_err(|_| "unknown")?;
    if !outside(&u) || u.scheme() != "https" {
        return Err("unknown".into());
    }
    OUTSIDE.post(u).form(&[("List-Unsubscribe", "One-Click")]).send().await.and_then(|r| r.error_for_status()).map_err(oops)?;
    Ok(())
}
