//! A real mail server (Dovecot) and a small sending server, for the tests and the preview. Linux only.
use crate::{Engine, vault::Memory};
use foldwing_shared::*;
use serde::de::DeserializeOwned;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::{Arc, Mutex};
use std::time::Duration;

pub struct Mailhouse {
    pub home: PathBuf,
    pub imap: u16,
    pub smtp: u16,
    child: Child,
}
fn free() -> u16 {
    TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port()
}
impl Mailhouse {
    /// Everybody's password is "paper". None if Dovecot is not installed.
    pub fn open(home: &Path) -> Option<Mailhouse> {
        let program = ["/usr/sbin/dovecot", "/usr/bin/dovecot"].into_iter().find(|p| Path::new(p).exists())?;
        let out = |c: &str| String::from_utf8(Command::new("id").arg(c).output().unwrap().stdout).unwrap().trim().to_string();
        let (user, group, uid, gid) = (out("-un"), out("-gn"), out("-u"), out("-g"));
        let imap = free();
        let h = home.display();
        std::fs::create_dir_all(home.join("mail")).unwrap();
        // Dovecot refuses to work as root, so there it keeps its own users and the mail belongs to another.
        let own = if uid == "0" { String::new() } else { format!("default_login_user = {user}\ndefault_internal_user = {user}\ndefault_internal_group = {group}\n") };
        let (mu, mg) = if uid == "0" { ("65534".to_string(), "65534".to_string()) } else { (uid, gid) };
        let conf = format!(
            "protocols = imap\nlisten = 127.0.0.1\nbase_dir = {h}/run\nstate_dir = {h}/state\nlog_path = {h}/log\nssl = no\ndisable_plaintext_auth = no\nfirst_valid_uid = 1\nfirst_valid_gid = 1\n\
             {own}\
             mail_location = maildir:{h}/mail/%n\nmail_uid = {mu}\nmail_gid = {mg}\n\
             passdb {{\n driver = static\n args = password=paper\n}}\nuserdb {{\n driver = static\n args = uid={mu} gid={mg} home={h}/mail/%n\n}}\n\
             service imap-login {{\n chroot =\n inet_listener imap {{\n  port = {imap}\n }}\n inet_listener imaps {{\n  port = 0\n }}\n}}\nservice anvil {{\n chroot =\n}}\nservice stats {{\n chroot =\n}}\n\
             namespace inbox {{\n inbox = yes\n separator = /\n mailbox Sent {{\n  auto = subscribe\n  special_use = \\Sent\n }}\n mailbox Junk {{\n  auto = subscribe\n  special_use = \\Junk\n }}\n mailbox Trash {{\n  auto = subscribe\n  special_use = \\Trash\n }}\n}}\n"
        );
        std::fs::write(home.join("conf"), conf).unwrap();
        for d in ["run", "state"] {
            std::fs::create_dir_all(home.join(d)).unwrap();
        }
        open_up(home);
        let child = Command::new(program).arg("-F").arg("-c").arg(home.join("conf")).spawn().ok()?;
        for _ in 0..100 {
            if TcpStream::connect(("127.0.0.1", imap)).is_ok() {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let smtp = l.local_addr().unwrap().port();
        let to = home.to_path_buf();
        std::thread::spawn(move || {
            for c in l.incoming().flatten() {
                let to = to.clone();
                std::thread::spawn(move || take(c, &to));
            }
        });
        Some(Mailhouse { home: home.into(), imap, smtp, child })
    }
    /// Puts an email into somebody's inbox.
    pub fn deliver(&self, name: &str, raw: &str) {
        drop_in(&self.home, name, raw.replace("\r\n", "\n").as_bytes());
    }
    /// A folder on the server, such as "Work.2026".
    pub fn folder(&self, name: &str, folder: &str) {
        let dir = self.home.join("mail").join(name);
        open_dirs(&dir);
        open_dirs(&dir.join(format!(".{folder}")));
    }
    pub fn account(&self, name: &str) -> Account {
        let s = |port| Server { host: "127.0.0.1".into(), port, security: Security::Plain };
        let mut full = name.to_string();
        full[..1].make_ascii_uppercase();
        Account { email: format!("{name}@foldwing.test"), name: full, profile: 1, imap: s(self.imap), smtp: s(self.smtp), ..Default::default() }
    }
}
impl Drop for Mailhouse {
    fn drop(&mut self) {
        let _ = Command::new("kill").arg(self.child.id().to_string()).status();
        let _ = self.child.wait();
    }
}
fn open_up(p: &Path) {
    use std::os::unix::fs::PermissionsExt;
    for p in [p.parent().unwrap().to_path_buf(), p.to_path_buf(), p.join("mail"), p.join("run")] {
        let _ = std::fs::set_permissions(p, std::fs::Permissions::from_mode(0o777));
    }
}
static COUNT: Mutex<u32> = Mutex::new(0);
/// A mail folder that the server may write to.
fn open_dirs(dir: &Path) {
    use std::os::unix::fs::PermissionsExt;
    for d in ["", "tmp", "new", "cur"] {
        let d = dir.join(d);
        let _ = std::fs::create_dir_all(&d);
        let _ = std::fs::set_permissions(&d, std::fs::Permissions::from_mode(0o777));
    }
}
fn drop_in(home: &Path, name: &str, raw: &[u8]) {
    use std::os::unix::fs::PermissionsExt;
    let dir = home.join("mail").join(name);
    open_dirs(&dir);
    let n = { let mut c = COUNT.lock().unwrap(); *c += 1; *c };
    let (tmp, new) = (dir.join(format!("tmp/{n}.test")), dir.join(format!("new/{:010}.{n}.test", 1_700_000_000 + n)));
    std::fs::write(&tmp, raw).unwrap();
    let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o666));
    std::fs::rename(tmp, new).unwrap();
}
/// Just enough SMTP.
fn take(c: TcpStream, home: &Path) {
    let mut w = c.try_clone().unwrap();
    let mut r = BufReader::new(c);
    let mut to: Vec<String> = vec![];
    let _ = w.write_all(b"220 test\r\n");
    let mut line = String::new();
    while { line.clear(); r.read_line(&mut line).unwrap_or(0) > 0 } {
        let up = line.to_uppercase();
        let say = if up.starts_with("EHLO") {
            "250-test\r\n250-8BITMIME\r\n250-SMTPUTF8\r\n250 AUTH PLAIN\r\n"
        } else if up.starts_with("AUTH PLAIN") {
            use base64::Engine;
            let ok = base64::engine::general_purpose::STANDARD.decode(line[10..].trim()).is_ok_and(|b| b.ends_with(b"\0paper"));
            if ok { "235 ok\r\n" } else { "535 no\r\n" }
        } else if up.starts_with("RCPT TO:") {
            let who = line[8..].split(['<', '>']).nth(1).unwrap_or("").to_string();
            if who.starts_with("nobody@") {
                "550 no such person\r\n"
            } else {
                to.push(who);
                "250 ok\r\n"
            }
        } else if up.starts_with("DATA") {
            let _ = w.write_all(b"354 go\r\n");
            let mut all = vec![];
            loop {
                let mut l = vec![];
                if r.read_until(b'\n', &mut l).unwrap_or(0) == 0 || l == b".\r\n" {
                    break;
                }
                all.extend_from_slice(if l.starts_with(b"..") { &l[1..] } else { &l });
            }
            for t in to.drain(..) {
                drop_in(home, t.split('@').next().unwrap(), &all);
            }
            "250 ok\r\n"
        } else if up.starts_with("QUIT") {
            let _ = w.write_all(b"221 bye\r\n");
            return;
        } else {
            "250 ok\r\n"
        };
        let _ = w.write_all(say.as_bytes());
    }
}
/// One computer with Foldwing on it.
pub struct Desk {
    pub e: Arc<Engine>,
    pub events: Arc<Mutex<Vec<Event>>>,
}
impl Desk {
    pub fn new(home: &Path) -> Desk {
        Self::with(home, |_| {})
    }
    /// `open` stands in for the browser.
    pub fn with(home: &Path, open: impl Fn(String) + Send + Sync + 'static) -> Desk {
        let events: Arc<Mutex<Vec<Event>>> = Default::default();
        let ev = events.clone();
        let e = Engine::start(home, Arc::new(Memory::default()), "en".into(), "test".into(), move |x| ev.lock().unwrap().push(x), open).unwrap();
        Desk { e, events }
    }
    pub async fn ask<T: DeserializeOwned>(&self, a: Ask) -> Result<T, String> {
        self.e.ask(a).await.map(|v| serde_json::from_value(v).unwrap())
    }
    pub async fn list(&self, place: Place, text: &str) -> Vec<Row> {
        self.ask(Ask::List(Query { place, text: text.into(), ..Default::default() })).await.unwrap()
    }
}
