//! Microsoft 365, played by a small stand-in that checks what Foldwing sends.
#![cfg(target_os = "linux")]
use base64::{Engine as _, engine::general_purpose::{STANDARD, URL_SAFE_NO_PAD}};
use foldwing_engine::{now, testing::*};
use foldwing_shared::*;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

macro_rules! until {
    ($what:expr) => {{
        let mut ok = false;
        for _ in 0..150 {
            if $what {
                ok = true;
                break;
            }
            tokio::time::sleep(Duration::from_millis(100)).await;
        }
        assert!(ok, "never happened: {}", stringify!($what));
    }};
}
#[derive(Default)]
struct Cloud {
    base: String,
    challenge: String,
    tokens: u32,
    mails: Vec<Mail>,
    /// Every change, in order: folder, email, removed.
    log: Vec<(String, usize, bool)>,
    busy: bool,
    away: Value,
    uploads: HashMap<String, usize>,
    photos: u32,
}
struct Mail {
    folder: String,
    raw: String,
    read: bool,
    flag: bool,
    categories: Value,
}
impl Cloud {
    fn put(&mut self, folder: &str, raw: String) -> usize {
        self.mails.push(Mail { folder: folder.into(), raw, read: folder != "in", flag: false, categories: json!([]) });
        let i = self.mails.len() - 1;
        self.log.push((folder.into(), i, false));
        i
    }
    fn head(m: &Mail, k: &str) -> String {
        m.raw.split("\r\n\r\n").next().unwrap().replace("\r\n ", " ").replace("\r\n\t", " ").lines().find_map(|l| l.strip_prefix(&format!("{k}: ")).map(String::from)).unwrap_or_default()
    }
    fn json(&self, i: usize) -> Value {
        let m = &self.mails[i];
        let who = |s: String| json!({"emailAddress": {"name": s.split('<').next().unwrap().trim().trim_matches('"'), "address": s.split(['<', '>']).nth(1).unwrap_or("")}});
        json!({"id": format!("id{i}"), "internetMessageId": Self::head(m, "Message-ID"), "conversationId": "c", "subject": Self::head(m, "Subject"), "from": who(Self::head(m, "From")), "toRecipients": [who(Self::head(m, "To"))],
            "receivedDateTime": chrono::Utc::now().to_rfc3339(), "isRead": m.read, "flag": {"flagStatus": if m.flag { "flagged" } else { "notFlagged" }}, "categories": m.categories, "bodyPreview": "preview"})
    }
    fn answer(&mut self, method: &str, path: &str, head: &str, body: &[u8]) -> (u16, Vec<u8>) {
        let j = |v: Value| (200, v.to_string().into_bytes());
        let (p, q) = path.split_once('?').unwrap_or((path, ""));
        if p == "/token" {
            let f: HashMap<String, String> = url::form_urlencoded::parse(body).into_owned().collect();
            assert!(!f.contains_key("client_secret") && f["client_id"] == "test-registration");
            if f["grant_type"] == "authorization_code" {
                assert_eq!(URL_SAFE_NO_PAD.encode(Sha256::digest(&f["code_verifier"])), self.challenge, "the one-time proof must fit");
            } else {
                assert_eq!(f["refresh_token"], format!("r{}", self.tokens));
            }
            self.tokens += 1;
            return j(json!({"access_token": format!("a{}", self.tokens), "refresh_token": format!("r{}", self.tokens), "expires_in": 3600}));
        }
        if let Some(u) = p.strip_prefix("/upload/") {
            *self.uploads.entry(u.into()).or_default() += body.len();
            assert!(!head.to_lowercase().contains("authorization"));
            return j(json!({}));
        }
        if !head.contains(&format!("Bearer a{}", self.tokens)) {
            return (401, vec![]);
        }
        // Microsoft asks for patience now and then.
        if std::mem::take(&mut self.busy) {
            return (429, vec![]);
        }
        let parts: Vec<&str> = p.trim_matches('/').split('/').collect();
        let at = |s: &str| s[2..].parse::<usize>().unwrap();
        match (method, &parts[1..]) {
            ("GET", []) => j(json!({"displayName": "Alice", "mail": "alice@firm.test"})),
            ("GET", ["photos", _, _]) => (404, vec![]),
            ("GET", ["photo", "$value"]) => (200, b"\x89PNG alice".to_vec()),
            ("GET", ["omar%40firm.test", "photos", "96x96", "$value"]) => {
                self.photos += 1;
                (200, b"\x89PNG omar".to_vec())
            }
            ("GET", ["mailFolders"]) => {
                let all = [("in", "Inbox"), ("sent", "Sent Items"), ("bin", "Deleted Items"), ("arc", "Archive"), ("own", "مشروع")];
                let list: Vec<Value> = all.iter().map(|f| json!({"id": f.0, "displayName": f.1, "childFolderCount": (f.0 == "own") as u8})).collect();
                j(json!({"value": list}))
            }
            ("GET", ["mailFolders", "own", "childFolders"]) => j(json!({"value": [{"id": "deep", "displayName": "A / B", "childFolderCount": 0}]})),
            ("GET", ["mailFolders", f]) => match *f {
                "inbox" => j(json!({"id": "in"})),
                "sentitems" => j(json!({"id": "sent"})),
                "deleteditems" => j(json!({"id": "bin"})),
                "archive" => j(json!({"id": "arc"})),
                _ => (404, vec![]),
            },
            ("GET", ["mailFolders", f, "messages", "delta"]) => {
                let from: usize = q.split("token=").nth(1).and_then(|t| t.parse().ok()).unwrap_or(0);
                let list: Vec<Value> = self.log[from..].iter().filter(|l| l.0 == *f).map(|l| if l.2 { json!({"id": format!("id{}", l.1), "@removed": {"reason": "changed"}}) } else { self.json(l.1) }).collect();
                j(json!({"value": list, "@odata.deltaLink": format!("{}{p}?token={}", self.base, self.log.len())}))
            }
            ("GET", ["messages", id, "$value"]) => (200, self.mails[at(id)].raw.clone().into_bytes()),
            ("PATCH", ["messages", id]) => {
                let v: Value = serde_json::from_slice(body).unwrap();
                let i = at(id);
                let m = &mut self.mails[i];
                m.read = v["isRead"].as_bool().unwrap();
                m.flag = v["flag"]["flagStatus"] == "flagged";
                if !v["categories"].is_null() {
                    m.categories = v["categories"].clone();
                }
                self.log.push((self.mails[i].folder.clone(), i, false));
                j(json!({}))
            }
            ("POST", ["messages", id, "move"]) => {
                let v: Value = serde_json::from_slice(body).unwrap();
                let i = at(id);
                let to = v["destinationId"].as_str().unwrap().to_string();
                let old = std::mem::replace(&mut self.mails[i].folder, to.clone());
                self.log.extend([(old, i, true), (to, i, false)]);
                j(json!({}))
            }
            ("DELETE", ["messages", id]) => {
                let i = at(id);
                self.log.push((self.mails[i].folder.clone(), i, true));
                (204, vec![])
            }
            ("POST", ["messages"]) => {
                assert!(body.len() < 4 << 20);
                let raw = String::from_utf8(STANDARD.decode(body).unwrap()).unwrap();
                let i = self.put("drafts", raw);
                j(self.json(i))
            }
            ("POST", ["messages", id, "attachments", "createUploadSession"]) => j(json!({"uploadUrl": format!("{}/upload/{id}", self.base)})),
            ("POST", ["messages", id, "send"]) => {
                let i = at(id);
                self.mails[i].folder = "sent".into();
                self.log.extend([("drafts".into(), i, true), ("sent".into(), i, false)]);
                (202, vec![])
            }
            ("PATCH", ["mailboxSettings"]) => {
                self.away = serde_json::from_slice::<Value>(body).unwrap()["automaticRepliesSetting"].clone();
                j(json!({}))
            }
            ("GET", ["mailboxSettings", _]) => j(self.away.clone()),
            x => panic!("{x:?}"),
        }
    }
}
fn serve(c: TcpStream, cloud: &Mutex<Cloud>) {
    let mut w = c.try_clone().unwrap();
    let mut r = BufReader::new(c);
    loop {
        let (mut head, mut n) = (String::new(), 0);
        loop {
            let mut l = String::new();
            if r.read_line(&mut l).unwrap_or(0) == 0 {
                return;
            }
            if let Some(v) = l.to_lowercase().strip_prefix("content-length:") {
                n = v.trim().parse().unwrap();
            }
            if l == "\r\n" {
                break;
            }
            head += &l;
        }
        let mut body = vec![0; n];
        r.read_exact(&mut body).unwrap();
        let mut f = head.split(' ');
        let (method, path) = (f.next().unwrap(), f.next().unwrap());
        let (code, out) = cloud.lock().unwrap().answer(method, path, &head, &body);
        let _ = w.write_all(format!("HTTP/1.1 {code} X\r\nContent-Length: {}\r\nRetry-After: 0\r\nContent-Type: application/json\r\n\r\n", out.len()).as_bytes());
        let _ = w.write_all(&out);
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn microsoft_365() {
    let l = TcpListener::bind("127.0.0.1:0").unwrap();
    let base = format!("http://127.0.0.1:{}", l.local_addr().unwrap().port());
    // Nothing else runs in this test program yet.
    unsafe { std::env::set_var("FOLDWING_TEST_GRAPH", &base) };
    let cloud = Arc::new(Mutex::new(Cloud { base, busy: true, away: json!({"status": "disabled"}), ..Default::default() }));
    let c = cloud.clone();
    std::thread::spawn(move || {
        for s in l.incoming().flatten() {
            let c = c.clone();
            std::thread::spawn(move || serve(s, &c));
        }
    });
    let mail = |id: &str, subject: &str, body: &str| format!("From: Omar <omar@firm.test>\r\nTo: Alice <alice@firm.test>\r\nSubject: {subject}\r\nMessage-ID: <{id}@firm>\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{body}");
    cloud.lock().unwrap().put("in", mail("a", "Budget", "The الميزانية is ready"));

    let dir = tempfile::tempdir().unwrap();
    let c = cloud.clone();
    // The browser: signs in and comes back to the address in the request.
    let d = Desk::with(dir.path(), move |page| {
        let q: HashMap<String, String> = url::Url::parse(&page).unwrap().query_pairs().into_owned().collect();
        c.lock().unwrap().challenge = q["code_challenge"].clone();
        let back = url::Url::parse(&q["redirect_uri"]).unwrap();
        let state = q["state"].clone();
        std::thread::spawn(move || {
            for s in ["forged", state.as_str()] {
                let mut t = TcpStream::connect(("127.0.0.1", back.port().unwrap())).unwrap();
                write!(t, "GET /?code=c&state={s} HTTP/1.1\r\n\r\n").unwrap();
                let mut a = String::new();
                let _ = t.read_to_string(&mut a);
                assert_eq!(a.contains("200 OK"), s != "forged");
            }
        });
    });
    let ask = Ask::AddSignIn { kind: Kind::Microsoft, email: "alice@firm.test".into(), profile: 2 };
    assert_eq!(d.ask::<Start>(Ask::Start).await.unwrap().signin, [false, true]);
    assert_eq!(d.ask::<i64>(Ask::AddSignIn { kind: Kind::Google, email: "a@gmail.com".into(), profile: 1 }).await, Err("no-registration".into()));
    d.ask::<()>(Ask::SaveSettings(Settings { microsoft_id: "test-registration".into(), ..Default::default() })).await.unwrap();
    let id: i64 = d.ask(ask).await.unwrap();
    until!(d.list(Place::Everywhere, "الميزانيه").await.len() == 1);
    let s: Start = d.ask(Ask::Start).await.unwrap();
    let names: Vec<_> = tree(&s.folders).into_iter().map(|b| b.path.replace(NEST, "|")).collect();
    assert_eq!(names, ["Inbox", "Sent Items", "Archive", "Deleted Items", "مشروع", "مشروع|A / B"]);
    let t = d.list(Place::Inbox, "").await[0].id;

    // Faces: one's own, a colleague's, asked for only once, and never for a forged sender.
    let face = async |p: &str| d.e.picture(p).await.map(|p| (p.0, String::from_utf8_lossy(&p.1[4..]).into_owned()));
    let png = |s: &str| Ok(("image/png".to_string(), s.to_string()));
    assert_eq!(face(&format!("own/{id}")).await, png(" alice"));
    let letter = d.list(Place::Inbox, "").await[0].face.unwrap();
    for _ in 0..2 {
        assert_eq!(face(&format!("face/{letter}")).await, png(" omar"));
    }
    assert_eq!(cloud.lock().unwrap().photos, 1);
    assert!(face("face/999").await.is_err());

    // Changes go up.
    let label: i64 = d.ask(Ask::SaveLabel(Label { id: 0, name: "مهم".into(), color: "sky".into() })).await.unwrap();
    for act in [Act::Read(true), Act::Pin(true), Act::Label(label, true), Act::Archive] {
        d.ask::<()>(Ask::Act { threads: vec![t], act }).await.unwrap();
    }
    until!({ let c = cloud.lock().unwrap(); let m = &c.mails[0]; m.folder == "arc" && m.read && m.flag && m.categories == json!(["مهم"]) });
    // And changes made elsewhere come down.
    {
        let mut c = cloud.lock().unwrap();
        c.put("in", mail("b", "Lunch", "Your login code is 482 913."));
        c.mails[0].folder = "in".into();
        c.log.extend([("arc".into(), 0, true), ("in".into(), 0, false)]);
    }
    d.ask::<()>(Ask::SyncNow).await.unwrap();
    until!(d.list(Place::Inbox, "").await.len() == 1 && d.list(Place::Everywhere, "lunch").await.len() == 1);
    // A new email tells, with its first words and its code. One that came back does not.
    let notes = || d.events.lock().unwrap().iter().filter_map(|e| if let Event::Notify(n) = e { Some(n.clone()) } else { None }).collect::<Vec<_>>();
    until!(!notes().is_empty());
    let n = notes();
    assert_eq!((n.len(), n[0].title.as_str(), n[0].text.as_str(), n[0].code.as_deref(), n[0].unread), (1, "Omar", "Lunch", Some("482913"), true));
    assert!(n[0].more.starts_with("Your login code is"));

    // Sending, small and large.
    let big = dir.path().join("big.bin");
    std::fs::write(&big, vec![7u8; 5_000_000]).unwrap();
    for files in [vec![], vec![Upload { name: "big.bin".into(), path: big.display().to_string(), size: 0, file: None }]] {
        d.ask::<i64>(Ask::Send { draft: Draft { account: id, to: vec![Person { name: "".into(), email: "x@else.test".into() }], bcc: vec![Person { name: "".into(), email: "hidden@else.test".into() }], subject: "Hi".into(), html: "hello".into(), files, ..Default::default() }, at: now() }).await.unwrap();
        until!(d.ask::<Vec<Outgoing>>(Ask::Outbox).await.unwrap().is_empty());
    }
    {
        let c = cloud.lock().unwrap();
        assert!(c.mails[2].folder == "sent" && c.mails[2].raw.contains("hidden@else.test"));
        assert_eq!(c.uploads["id3"], 5_000_000);
    }
    assert_eq!(d.e.db().number("SELECT COUNT(*) FROM messages WHERE mine = 1", []).unwrap(), 2);

    let w = Away { on: true, inside: "Back <soon>\nAlice".into(), outside: "".into() };
    d.ask::<()>(Ask::SetAway { account: id, away: w.clone() }).await.unwrap();
    assert_eq!(d.ask::<Away>(Ask::Away(id)).await.unwrap(), w);
}
