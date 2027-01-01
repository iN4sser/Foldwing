//! Foldwing in a web browser, with a mail server and made-up emails, for working on the interface.
//! Build the interface first (`trunk build` in `ui`), then: cargo run -p foldwing-engine --example preview
#[cfg(not(target_os = "linux"))]
fn main() {
    println!("The preview needs Linux and Dovecot.");
}
#[cfg(target_os = "linux")]
#[tokio::main]
async fn main() {
    linux::run().await
}
#[cfg(target_os = "linux")]
mod linux {
    use foldwing_engine::{now, testing::*};
    use foldwing_shared::*;
    use serde_json::{Value, json};
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::{TcpListener, TcpStream};
    use std::sync::Arc;

    const SHIM: &str = r#"<script>window.__TAURI__={core:{invoke:async(c,a)=>{const r=await fetch('/call/'+c,{method:'POST',body:JSON.stringify(a)});if(r.headers.get('content-type')=='application/octet-stream')return r.arrayBuffer();const j=await r.json();if(r.ok)return j;throw j},convertFileSrc:(p,s)=>'/'+s+'/'+p},event:{listen:async(n,f)=>{const s=window.__s||(window.__s=new EventSource('/events'));s.addEventListener(n,e=>f({payload:JSON.parse(e.data)}))}}}</script>"#;
    const MAILS: &str = include_str!("mails.txt");

    pub async fn run() {
        let dir = std::env::temp_dir().join("foldwing-preview");
        let _ = std::fs::remove_dir_all(&dir);
        let house = Mailhouse::open(&dir.join("house")).expect("Dovecot");
        let fill = |m: &str, name: &str| {
            let (head, body) = m.trim_start().split_once("\n\n").unwrap();
            let ago: i64 = head.lines().find_map(|l| l.strip_prefix("Ago: ")).unwrap().parse().unwrap();
            let date = chrono::DateTime::from_timestamp(now() - ago * 60, 0).unwrap().to_rfc2822();
            let head: Vec<&str> = head.lines().filter(|l| !l.starts_with("Ago: ") && !l.starts_with("Box: ")).collect();
            house.deliver(name, &format!("{}\nDate: {date}\nMIME-Version: 1.0\n\n{body}", head.join("\n")));
        };
        for m in MAILS.split("\n=====\n") {
            fill(m, if m.contains("Box: work") { "layla.work" } else { "layla" });
        }
        for f in ["Drafts", "Archive", "Work.2026.Invoices", "Work.2025", "رحلات", "Recipes"] {
            house.folder("layla", &encoded(f));
        }
        house.folder("layla.work", "Drafts");
        house.folder("layla.work", "Team");
        let d = Arc::new(Desk::new(&dir.join("desk")));
        if std::env::args().nth(1).as_deref() != Some("empty") {
            for (name, profile) in [("layla", 1), ("layla.work", 2)] {
                let a = Account { name: "Layla Haddad".into(), profile, signature: "<div>Layla Haddad</div>".into(), ..house.account(name) };
                d.ask::<i64>(Ask::AddPassword { account: a, password: "paper".into() }).await.unwrap();
            }
        }
        let l = TcpListener::bind("127.0.0.1:1450").unwrap();
        println!("http://127.0.0.1:1450");
        let rt = tokio::runtime::Handle::current();
        tokio::task::spawn_blocking(move || {
            for c in l.incoming().flatten() {
                let (d, rt) = (d.clone(), rt.clone());
                std::thread::spawn(move || serve(c, &d, &rt));
            }
        })
        .await
        .unwrap();
    }
    /// Folder names on the disk of the mail server.
    fn encoded(name: &str) -> String {
        if name.is_ascii() { name.into() } else { "&BjEGLQZEBicGKg-".into() }
    }
    fn serve(c: TcpStream, d: &Desk, rt: &tokio::runtime::Handle) {
        let mut w = c.try_clone().unwrap();
        let mut r = BufReader::new(c);
        let mut first = String::new();
        let _ = r.read_line(&mut first);
        let mut n = 0;
        loop {
            let mut l = String::new();
            if r.read_line(&mut l).unwrap_or(0) < 3 {
                break;
            }
            if let Some(v) = l.to_lowercase().strip_prefix("content-length:") {
                n = v.trim().parse().unwrap_or(0);
            }
        }
        let mut body = vec![0; n];
        let _ = r.read_exact(&mut body);
        let path = first.split(' ').nth(1).unwrap_or("/").to_string();
        let mut say = |code: u16, mime: &str, b: &[u8]| {
            let _ = w.write_all(format!("HTTP/1.1 {code} X\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", b.len()).as_bytes());
            let _ = w.write_all(b);
        };
        if path == "/events" {
            let mut at = d.events.lock().unwrap().len();
            let _ = w.write_all(b"HTTP/1.1 200 X\r\nContent-Type: text/event-stream\r\n\r\n");
            loop {
                std::thread::sleep(std::time::Duration::from_millis(50));
                let new: Vec<Event> = d.events.lock().unwrap()[at..].to_vec();
                at += new.len();
                for e in new {
                    if w.write_all(format!("event: engine\ndata: {}\n\n", serde_json::to_string(&e).unwrap()).as_bytes()).is_err() {
                        return;
                    }
                }
            }
        }
        if let Some(cmd) = path.strip_prefix("/call/") {
            let v: Value = serde_json::from_slice(&body).unwrap_or_default();
            if cmd == "language" {
                return match d.e.language(v["pair"].as_str().unwrap(), v["part"].as_str().unwrap()) {
                    Ok(b) => say(200, "application/octet-stream", &b),
                    Err(e) => say(500, "application/json", json!(e).to_string().as_bytes()),
                };
            }
            let r = match cmd {
                "ask" => match serde_json::from_value::<Ask>(v["ask"].clone()) {
                    Ok(a) => rt.block_on(d.e.ask(a)),
                    Err(e) => Err(e.to_string()),
                },
                "pick_files" => Ok(json!([{"name": "Cargo.toml", "path": "Cargo.toml", "size": 900, "file": null}])),
                "save_file" => Ok(json!(true)),
                _ => Ok(Value::Null),
            };
            return match r {
                Ok(v) => say(200, "application/json", v.to_string().as_bytes()),
                Err(e) => say(500, "application/json", json!(e).to_string().as_bytes()),
            };
        }
        if let Some(p) = path.strip_prefix("/letter/") {
            return match rt.block_on(d.e.picture(p)) {
                Ok((m, b)) => say(200, &m, &b),
                Err(_) => say(404, "text/plain", b""),
            };
        }
        let file = if path == "/" { "index.html" } else { path.trim_start_matches('/') };
        match std::fs::read(format!("{}/../../ui/dist/{file}", env!("CARGO_MANIFEST_DIR"))) {
            Ok(b) => {
                let mime = match file.rsplit('.').next().unwrap() { "html" => "text/html", "js" => "text/javascript", "css" => "text/css", "wasm" => "application/wasm", "woff2" => "font/woff2", _ => "application/octet-stream" };
                let b = if file == "index.html" { String::from_utf8(b).unwrap().replace("<head>", &format!("<head>{SHIM}")).into_bytes() } else { b };
                say(200, mime, &b)
            }
            Err(_) => say(404, "text/plain", b""),
        }
    }
}
