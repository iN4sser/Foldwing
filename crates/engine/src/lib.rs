//! The engine of Foldwing. It knows nothing about windows: the interface asks with `Ask` and listens to `Event`.
mod clean;
mod discover;
mod faces;
mod graph;
mod imap;
mod learn;
pub mod letter;
pub mod net;
mod send;
mod signin;
mod sort;
pub mod store;
#[cfg(all(unix, debug_assertions))]
pub mod testing;
pub mod vault;

use foldwing_shared::*;
use letter::Mail;
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use store::{Res, Store, oops};
use tokio::sync::Notify;
use vault::Vault;

pub fn now() -> i64 {
    chrono::Utc::now().timestamp()
}

/// The line between the interface and the worker that looks after one account.
#[derive(Default)]
pub struct Hub {
    pub wake: Notify,
    called: AtomicBool,
    /// Look into every folder, not only the inbox.
    all: AtomicBool,
    wishes: Mutex<Vec<i64>>,
    /// Folders to look into soon.
    look: Mutex<HashSet<i64>>,
    status: Mutex<Status>,
    worker: Mutex<Option<tokio::task::AbortHandle>>,
}
impl Hub {
    fn call(&self) {
        self.called.store(true, Relaxed);
        self.wake.notify_one();
    }
    fn everything(&self) -> bool {
        self.all.swap(false, Relaxed)
    }
    fn called(&self) -> bool {
        self.called.load(Relaxed)
    }
    fn answered(&self) {
        self.called.store(false, Relaxed);
    }
    fn wish(&self, id: i64) {
        let mut w = self.wishes.lock().unwrap();
        if !w.contains(&id) {
            w.push(id);
        }
        drop(w);
        self.call();
    }
    fn wishes(&self) -> Vec<i64> {
        std::mem::take(&mut self.wishes.lock().unwrap())
    }
    fn look(&self, folder: i64) {
        self.look.lock().unwrap().insert(folder);
        self.call();
    }
    fn looks(&self) -> HashSet<i64> {
        std::mem::take(&mut self.look.lock().unwrap())
    }
    fn set(&self, e: &Engine, f: impl FnOnce(&mut Status)) {
        let mut s = self.status.lock().unwrap();
        let old = s.clone();
        f(&mut s);
        if *s != old {
            e.emit(Event::Status(s.clone()));
        }
    }
    fn busy(&self, e: &Engine, on: bool) {
        self.set(e, |s| {
            s.busy = on;
            s.error.clear();
            if !on {
                s.left = 0;
            }
        });
    }
    fn left(&self, e: &Engine, account: i64, since: i64) {
        let n = e.db().number("SELECT COUNT(*) FROM messages WHERE account = ?1 AND ready = 0 AND date >= ?2 AND size < 26214400 AND tries < 3", [account, since]).unwrap_or(0);
        self.set(e, |s| s.left = n as u32);
    }
}

pub struct Engine {
    store: Mutex<Store>,
    vault: Arc<dyn Vault>,
    on: Box<dyn Fn(Event) + Send + Sync>,
    /// Opens a page in the person's browser.
    open: Box<dyn Fn(String) + Send + Sync>,
    hubs: Mutex<HashMap<i64, Arc<Hub>>>,
    tokens: Mutex<HashMap<String, (String, Instant)>>,
    /// Two renewals at the same time could make each other invalid.
    renewing: tokio::sync::Mutex<()>,
    cancel: Notify,
    learning: tokio::sync::Mutex<()>,
    /// Pictures of senders being fetched now, and how many websites may be asked at once.
    drawing: Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>,
    few: tokio::sync::Semaphore,
    locale: String,
    version: String,
    home: PathBuf,
}
impl Engine {
    /// Opens the mail in `home` and starts looking after all accounts. Needs a Tokio runtime around it.
    pub fn start(home: &Path, vault: Arc<dyn Vault>, locale: String, version: String, on: impl Fn(Event) + Send + Sync + 'static, open: impl Fn(String) + Send + Sync + 'static) -> Res<Arc<Engine>> {
        net::begin();
        std::fs::create_dir_all(home).map_err(oops)?;
        #[cfg(unix)]
        {
            // Nobody else on this computer may read the mail.
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(home, std::fs::Permissions::from_mode(0o700));
        }
        let store = Store::open(&home.join("mail.db"))?;
        if store.things::<Profile>("profile")?.is_empty() {
            let p = |name: &str, color: &str| Profile { name: name.into(), color: color.into(), from: 8 * 60, to: 17 * 60, days: [true, true, true, true, true, false, false], ..Default::default() };
            store.save("profile", 0, &p("personal", "sky"))?;
            store.save("profile", 0, &p("work", "amber"))?;
        }
        let e = Arc::new(Engine {
            store: Mutex::new(store),
            vault,
            on: Box::new(on),
            open: Box::new(open),
            hubs: Default::default(),
            tokens: Default::default(),
            renewing: Default::default(),
            cancel: Notify::new(),
            learning: Default::default(),
            drawing: Default::default(),
            few: tokio::sync::Semaphore::new(4),
            locale,
            version,
            home: home.to_path_buf(),
        });
        let all = e.db().accounts()?;
        for a in all {
            e.look_after(a.id);
        }
        let weak = Arc::downgrade(&e);
        tokio::spawn(async move {
            let mut last = now();
            loop {
                tokio::time::sleep(Duration::from_secs(1)).await;
                let Some(e) = weak.upgrade() else { return };
                if let Err(x) = e.tick(&mut last) {
                    log::warn!("tick: {x}");
                }
            }
        });
        Ok(e)
    }
    pub fn db(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(|p| p.into_inner())
    }
    pub(crate) fn emit(&self, e: Event) {
        (self.on)(e)
    }
    fn hub(&self, account: i64) -> Option<Arc<Hub>> {
        self.hubs.lock().unwrap().get(&account).cloned()
    }
    /// Full emails newer than this are kept here.
    fn since(&self) -> i64 {
        match self.db().settings().keep {
            0 => 0,
            d => now() - d as i64 * DAY,
        }
    }
    fn lang(&self) -> Lang {
        Lang::choose(&self.db().settings().lang, &self.locale)
    }

    fn look_after(self: &Arc<Self>, id: i64) {
        let hub = Arc::new(Hub::default());
        hub.status.lock().unwrap().account = id;
        if let Some(old) = self.hubs.lock().unwrap().insert(id, hub.clone())
            && let Some(w) = old.worker.lock().unwrap().take()
        {
            w.abort();
        }
        let weak = Arc::downgrade(self);
        let h = hub.clone();
        let task = tokio::spawn(async move {
            let mut wait = 5;
            loop {
                let Some(e) = weak.upgrade() else { return };
                let Ok(a) = e.db().account(id) else { return };
                let began = Instant::now();
                let r = if a.kind == Kind::Microsoft { graph::keep(&e, id, &h).await } else { imap::keep(&e, id, &h).await };
                let code = r.err().unwrap_or_default();
                log::info!("account {id}: {code}");
                let ours = matches!(code.as_str(), "password" | "sign-in" | "needs-admin" | "no-registration" | "no-vault");
                // A connection that lasted a while and then broke is nothing to worry about.
                let calm = code == "offline" && began.elapsed() > Duration::from_secs(60);
                wait = if calm { 2 } else if ours { 1800 } else { (wait * 2).min(300) };
                h.set(&e, |s| {
                    s.busy = false;
                    if !calm {
                        s.error = code;
                    }
                });
                drop(e);
                tokio::select! { _ = tokio::time::sleep(Duration::from_secs(wait)) => {}, _ = h.wake.notified() => {} }
            }
        });
        *hub.worker.lock().unwrap() = Some(task.abort_handle());
    }
    fn tick(self: &Arc<Self>, last: &mut i64) -> Res<()> {
        let (before, now) = (std::mem::replace(last, now()), now());
        // The computer was asleep, so every connection is stale.
        if now - before > 90 {
            let all = self.db().accounts()?;
            for a in all {
                self.look_after(a.id);
            }
        }
        self.post()?;
        let l = self.lang();
        let woken = self.db().all("SELECT thread, CASE WHEN name = '' THEN addr ELSE name END, subject, snippet, MAX(date) FROM messages WHERE snooze > ?1 AND snooze <= ?2 GROUP BY thread", [before, now], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)))?;
        let late = self.db().all("SELECT f.thread, (SELECT subject FROM messages m WHERE m.thread = f.thread ORDER BY date LIMIT 1) FROM follow f WHERE due <= ?1 AND told = 0", [now], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Option<String>>(1)?)))?;
        if woken.is_empty() && late.is_empty() {
            return Ok(());
        }
        let notify = self.db().settings().notify;
        self.db().run("UPDATE follow SET told = 1 WHERE due <= ?1", [now])?;
        for (t, title, text, more) in woken {
            if notify {
                self.emit(Event::Notify(Note { threads: vec![t], title, text, more, code: None, unread: true }));
            }
        }
        for (t, subject) in late {
            if notify {
                self.emit(Event::Notify(Note { threads: vec![t], title: text::N_FOLLOW.get(l).into(), text: subject.unwrap_or_default(), ..Default::default() }));
            }
        }
        self.emit(Event::Changed);
        Ok(())
    }
    /// Ends reminders whose answer has come. Another computer's clock can be a little behind this one.
    fn answered(&self) -> Res<bool> {
        Ok(self.db().run("DELETE FROM follow WHERE EXISTS (SELECT 1 FROM messages m WHERE m.thread = follow.thread AND m.mine = 0 AND (m.date > follow.since OR m.id > follow.last AND m.date > follow.since - 3600) AND m.grp = 0)", [])? > 0)
    }
    /// New emails in the inbox: rules first, then the notification.
    fn arrived(&self, a: &Account, ids: &[i64]) -> Res<()> {
        self.answered()?;
        let s = self.db().settings();
        let l = self.lang();
        let mut tell = vec![];
        {
            let db = self.db();
            let rules = db.things::<Rule>("rule")?;
            for &id in ids {
                let Some((t, name, addr, recipients, subject, snippet, seen, mine, grp, date)) = db.one("SELECT thread, name, addr, recipients, subject, snippet, seen, mine, grp, date FROM messages WHERE id = ?1", [id], |r| {
                    Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?, r.get::<_, String>(5)?, r.get::<_, bool>(6)?, r.get::<_, bool>(7)?, r.get::<_, i64>(8)?, r.get::<_, i64>(9)?))
                })?
                else {
                    continue;
                };
                if mine {
                    continue;
                }
                let mail = match db.raw_of(id)? {
                    Some(raw) => Mail::read(&raw),
                    None => Mail { from: Person { name: name.clone(), email: addr.clone() }, to: vec![Person { name: recipients, email: "".into() }], subject: subject.clone(), text: snippet.clone(), ..Default::default() },
                };
                for (_, r) in rules.iter().filter(|r| sort::matches(&r.1, &mail)) {
                    for act in &r.actions {
                        // A rule whose folder is gone must not stop the mail.
                        if let Err(e) = db.act_one(t, (!matches!(act, Act::Label(..) | Act::Pin(_))).then_some(id), act, now()) {
                            log::warn!("rule: {e}");
                        }
                    }
                }
                let still = db.number("SELECT COUNT(*) FROM messages m JOIN folders f ON f.id = m.folder WHERE m.id = ?1 AND f.role = 1 AND m.seen = 0", [id])? > 0;
                if still && !seen && now() - date < DAY && (grp == 0 || !s.people_only) {
                    let more = if mail.text.trim().is_empty() { snippet } else { sort::snippet(&mail.text) };
                    tell.push(Note { threads: vec![t], code: sort::code(&subject, &mail.text), title: if name.is_empty() { addr } else { name }, text: subject, more, unread: true });
                }
            }
        }
        if !s.notify || !self.awake(a)? {
            return Ok(());
        }
        // Somebody waits for a code, so it never disappears among the others.
        let (codes, mut rest): (Vec<_>, Vec<_>) = tell.into_iter().partition(|n: &Note| n.code.is_some());
        if rest.len() > 3 {
            let title = text::N_MANY.get(l).replace("{}", &rest.len().to_string());
            let more = rest.iter().map(|n| n.title.as_str()).collect::<Vec<_>>().join(", ").chars().take(180).collect();
            rest = vec![Note { threads: rest.iter().flat_map(|n| n.threads.clone()).collect(), title, text: a.email.clone(), more, code: None, unread: true }];
        }
        for n in rest.into_iter().chain(codes) {
            self.emit(Event::Notify(n));
        }
        Ok(())
    }
    /// Whether the profile of this account wants notifications at this hour.
    fn awake(&self, a: &Account) -> Res<bool> {
        use chrono::{Datelike, Timelike};
        let Some((_, p)) = self.db().things::<Profile>("profile")?.into_iter().find(|p| p.0 == a.profile) else { return Ok(true) };
        let t = chrono::Local::now();
        let m = t.hour() * 60 + t.minute();
        let inside = if p.from <= p.to { (p.from..p.to).contains(&m) } else { m >= p.from || m < p.to };
        Ok(!p.hours || (inside && p.days[t.weekday().num_days_from_sunday() as usize]))
    }

    fn key(a: &Account) -> String {
        format!("{:?}:{}", a.kind, a.email.to_lowercase())
    }
    async fn recall(&self, key: &str) -> Res<Option<String>> {
        let (v, k) = (self.vault.clone(), key.to_string());
        tokio::task::spawn_blocking(move || v.get(&k)).await.map_err(oops)?
    }
    async fn remember(&self, key: &str, secret: &str) -> Res<()> {
        let (v, k, s) = (self.vault.clone(), key.to_string(), secret.to_string());
        tokio::task::spawn_blocking(move || v.set(&k, &s)).await.map_err(oops)?
    }
    /// The password, or a fresh access token.
    pub(crate) async fn secret(&self, a: &Account) -> Res<String> {
        let a = match a.owner {
            Some(o) => self.db().account(o)?,
            None => a.clone(),
        };
        let key = Self::key(&a);
        if a.kind == Kind::Password {
            return self.recall(&key).await?.ok_or("password".into());
        }
        let _one = self.renewing.lock().await;
        if let Some((t, until)) = self.tokens.lock().unwrap().get(&key)
            && *until > Instant::now()
        {
            return Ok(t.clone());
        }
        let old = self.recall(&key).await?.ok_or("sign-in")?;
        let service = signin::service(a.kind, &self.db().settings())?;
        let t = signin::refresh(&service, &old).await?;
        // Microsoft gives a new one each time.
        if !t.refresh_token.is_empty() && t.refresh_token != old {
            self.remember(&key, &t.refresh_token).await?;
        }
        self.keep_token(&key, &t);
        Ok(t.access_token)
    }
    fn keep_token(&self, key: &str, t: &signin::Tokens) {
        self.tokens.lock().unwrap().insert(key.into(), (t.access_token.clone(), Instant::now() + Duration::from_secs(t.expires_in.max(300) - 120)));
    }
    pub(crate) fn forget_token(&self, a: &Account) {
        if let Ok(a) = a.owner.map_or(Ok(a.clone()), |o| self.db().account(o)) {
            self.tokens.lock().unwrap().remove(&Self::key(&a));
        }
    }
    /// Keeps one account for each address. Signing in again repairs the old one.
    fn admit(self: &Arc<Self>, a: Account) -> Res<i64> {
        let old = self.db().accounts()?.into_iter().find(|o| o.email.eq_ignore_ascii_case(&a.email));
        let a = match old {
            Some(o) => Account { kind: a.kind, user: a.user, imap: a.imap, smtp: a.smtp, ..o },
            None => Account { id: 0, ..a },
        };
        let id = self.db().save("account", a.id, &a)?;
        self.look_after(id);
        self.emit(Event::Changed);
        Ok(id)
    }
    async fn add_password(self: &Arc<Self>, mut a: Account, password: String) -> Res<i64> {
        a.email = a.email.trim().into();
        a.kind = Kind::Password;
        if !send::valid(&a.email) {
            return Err("bad-address".into());
        }
        if a.user.trim().is_empty() {
            a.user = a.email.clone();
        }
        // Google shows app passwords with spaces that do not belong to them.
        let password = if a.imap.host == "imap.gmail.com" { password.replace(' ', "") } else { password };
        let mut s = imap::connect(&a, &password).await?;
        let _ = s.logout().await;
        match tokio::time::timeout(Duration::from_secs(40), send::smtp(&a, &password)?.test_connection()).await {
            Ok(Ok(true)) => {}
            Ok(Err(e)) => return Err(send::lost(e)),
            _ => return Err("smtp-offline".into()),
        }
        self.remember(&Self::key(&a), &password).await?;
        self.admit(a)
    }
    async fn add_sign_in(self: &Arc<Self>, kind: Kind, email: String, profile: i64) -> Res<i64> {
        let service = signin::service(kind, &self.db().settings())?;
        let l = self.lang();
        let dir = if l == Lang::Ar { "rtl" } else { "ltr" };
        let done = format!("<!doctype html><html dir={dir}><meta charset=utf-8><meta name=viewport content='width=device-width'><title>Foldwing</title><body style='font:18px system-ui;display:grid;place-items:center;height:90vh;text-align:center'><p>{}</p>", text::SIGNED_IN_PAGE.get(l));
        let t = tokio::select! {
            t = signin::sign_in(&service, &email, |u| (self.open)(u), &done) => t?,
            _ = self.cancel.notified() => return Err("cancelled".into()),
        };
        let mut a = Account { kind, profile, ..Default::default() };
        if kind == Kind::Google {
            a.email = signin::email(&t.id_token).unwrap_or(email);
            a.user = a.email.clone();
            let f = discover::google();
            (a.imap, a.smtp) = (f.imap, f.smtp);
        } else {
            // The address is only known after asking, so the key is kept under a passing name.
            self.keep_token("Microsoft:", &t);
            let who = graph::Graph::new(self, &a).who().await;
            self.tokens.lock().unwrap().remove("Microsoft:");
            (a.name, a.email) = who?;
            a.user = a.email.clone();
        }
        if t.refresh_token.is_empty() || !send::valid(&a.email) {
            return Err("sign-in-failed".into());
        }
        self.remember(&Self::key(&a), &t.refresh_token).await?;
        self.keep_token(&Self::key(&a), &t);
        self.admit(a)
    }
    fn open_thread(&self, t: i64, images: bool, base: &str) -> Res<Thread> {
        let db = self.db();
        let images = images || db.settings().images;
        let mut letters = vec![];
        for (id, account, seen, mine, ready) in db.letters(t)? {
            let (name, addr, date, subject, snippet) = db.one("SELECT name, addr, date, subject, snippet FROM messages WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?.ok_or("gone")?;
            let mut l = Letter { id, account, from: Person { name, email: addr }, date, subject, snippet, unread: !seen, mine, ..Default::default() };
            match db.raw_of(id)? {
                Some(raw) => {
                    let m = Mail::read(&raw);
                    l.ready = true;
                    l.lang = learn::spoken(&format!("{} {}", m.text, m.subject));
                    match &m.html {
                        Some(h) => {
                            let c = clean::incoming(h, id, images, base);
                            (l.html, l.css, l.paper, l.trackers, l.hidden) = (c.html, c.css, c.paper, c.trackers, c.hidden);
                        }
                        None => l.html = clean::lines(&m.text),
                    }
                    l.files = db.files_of(id)?;
                    if !mine {
                        l.warnings = sort::warnings(&m, db.namesake(&m.from)?);
                    }
                    l.unsubscribe = m.unsubscribe.is_some() && !mine;
                    (l.to, l.cc, l.reply) = (m.to, m.cc, m.reply);
                }
                None => {
                    l.ready = false;
                    if let Some(h) = self.hub(account).filter(|_| !ready) {
                        h.wish(id);
                    }
                }
            }
            letters.push(l);
        }
        if letters.is_empty() {
            return Err("gone".into());
        }
        let inbox = db.number("SELECT COUNT(*) FROM messages m JOIN folders f ON f.id = m.folder WHERE m.thread = ?1 AND f.role = 1", [t])? > 0;
        let mut row = db.row(t, false)?;
        row.snoozed = Some(db.number("SELECT MAX(snooze) FROM messages WHERE thread = ?1", [t])?).filter(|s| *s > now());
        Ok(Thread { row, letters, inbox, group: db.group(t)? })
    }
    async fn unsubscribe(&self, id: i64) -> Res<String> {
        let (raw, account) = {
            let db = self.db();
            (db.raw_of(id)?.ok_or("offline")?, db.number("SELECT account FROM messages WHERE id = ?1", [id])?)
        };
        let (list, one_click) = Mail::read(&raw).unsubscribe.ok_or("unknown")?;
        let all: Vec<&str> = list.split('<').skip(1).filter_map(|p| p.split('>').next()).collect();
        let web = all.iter().find(|u| u.starts_with("https://"));
        if let Some(u) = web.filter(|_| one_click) {
            net::unsubscribe(u).await?;
            return Ok(String::new());
        }
        if let Some(m) = all.iter().find(|u| u.starts_with("mailto:")) {
            let u = url::Url::parse(m).map_err(oops)?;
            let get = |k: &str| u.query_pairs().find(|p| p.0.eq_ignore_ascii_case(k)).map(|p| p.1.into_owned());
            let to = Person { email: u.path().replace("%40", "@"), ..Default::default() };
            let d = Draft { account, to: vec![to], subject: get("subject").unwrap_or("unsubscribe".into()), html: clean::plain(&get("body").unwrap_or_default()), ..Default::default() };
            self.queue(d, now())?;
            return Ok(String::new());
        }
        web.or(all.iter().find(|u| u.starts_with("http://"))).map(|u| u.to_string()).ok_or("unknown".into())
    }
    /// One file of a language, for the translator in the interface.
    pub fn language(&self, pair: &str, part: &str) -> Res<Vec<u8>> {
        learn::read(&self.home, pair, part)
    }
    /// A picture inside an email, where `path` is what `clean` wrote after the base, or the face of a person.
    pub async fn picture(self: &Arc<Self>, path: &str) -> Res<(String, Vec<u8>)> {
        use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
        let plain = |s: &str| B64.decode(s).ok().and_then(|b| String::from_utf8(b).ok()).ok_or("no-file".to_string());
        let parts: Vec<&str> = path.trim_start_matches('/').split('/').collect();
        match parts[..] {
            ["cid", letter, cid] => {
                let raw = self.db().raw_of(letter.parse().map_err(|_| "no-file")?)?.ok_or("no-file")?;
                let (mime, data) = letter::inline(&raw, &plain(cid)?).ok_or("no-file")?;
                // An SVG could carry a program.
                if mime.starts_with("image/") && !mime.contains("svg") { Ok((mime, data)) } else { Err("no-file".into()) }
            }
            ["file", id] => {
                let (_, mime, data) = self.db().file(id.parse().map_err(|_| "no-file")?)?;
                if mime.starts_with("image/") && !mime.contains("svg") { Ok((mime, data)) } else { Err("no-file".into()) }
            }
            ["face", letter] => self.face(letter.parse().map_err(|_| "no-file")?).await,
            ["own", account] => self.own_face(account.parse().map_err(|_| "no-file")?).await,
            ["who", addr] => self.face_of(&plain(addr)?).await,
            ["web", url] => net::picture(&plain(url)?).await,
            _ => Err("no-file".into()),
        }
    }
    /// A file of an email: its name and content.
    pub fn file(&self, id: i64) -> Res<(String, Vec<u8>)> {
        let (name, _, data) = self.db().file(id)?;
        Ok((name, data))
    }
    fn wake_all(&self) {
        for h in self.hubs.lock().unwrap().values() {
            h.all.store(true, Relaxed);
            h.call();
        }
    }

    pub async fn ask(self: &Arc<Self>, ask: Ask) -> Res<Value> {
        fn say(v: impl serde::Serialize) -> Res<Value> {
            serde_json::to_value(v).map_err(oops)
        }
        fn named<T>(v: Vec<(i64, T)>, f: impl Fn(i64, T) -> T) -> Vec<T> {
            v.into_iter().map(|(i, t)| f(i, t)).collect()
        }
        match ask {
            Ask::Start => {
                let statuses = self.hubs.lock().unwrap().values().map(|h| h.status.lock().unwrap().clone()).collect();
                let db = self.db();
                let settings = db.settings();
                say(Start {
                    signin: [Kind::Google, Kind::Microsoft].map(|k| signin::service(k, &settings).is_ok()),
                    settings,
                    locale: self.locale.clone(),
                    version: self.version.clone(),
                    profiles: named(db.things("profile")?, |id, p: Profile| Profile { id, ..p }),
                    accounts: db.accounts()?,
                    folders: db.folders()?,
                    labels: db.labels()?,
                    statuses,
                })
            }
            Ask::SaveSettings(s) => {
                let old = self.db().settings();
                self.db().save_settings(&s)?;
                if old.keep != s.keep || old.microsoft_id != s.microsoft_id {
                    self.wake_all();
                }
                say(())
            }
            Ask::Counts(q) => say(self.db().counts(&q, now())?),
            Ask::List(q) => say(self.db().list(&q, now())?),
            Ask::Open { thread, images, base } => say(self.open_thread(thread, images, &base)?),
            Ask::Act { threads, act } => {
                let accounts: HashSet<i64> = {
                    let db = self.db();
                    db.act(&threads, &act, now())?;
                    threads.iter().map(|t| db.number("SELECT account FROM messages WHERE thread = ?1", [t])).collect::<Res<_>>()?
                };
                if !matches!(act, Act::Snooze(_) | Act::Follow(_) | Act::Group(_)) {
                    for h in accounts.iter().filter_map(|a| self.hub(*a)) {
                        h.call();
                    }
                }
                self.emit(Event::Changed);
                say(())
            }
            Ask::Discover(email) => say(discover::discover(&email).await?),
            Ask::AddPassword { account, password } => say(self.add_password(account, password).await?),
            Ask::AddSignIn { kind, email, profile } => say(self.add_sign_in(kind, email, profile).await?),
            Ask::CancelSignIn => {
                self.cancel.notify_waiters();
                say(())
            }
            Ask::AddShared { owner, email } => {
                let o = self.db().account(owner)?;
                let a = Account { kind: Kind::Microsoft, email: email.trim().into(), name: email.split('@').next().unwrap_or("").into(), profile: o.profile, owner: Some(owner), ..Default::default() };
                if !send::valid(&a.email) {
                    return Err("bad-address".into());
                }
                graph::Graph::new(self, &a).open().await.map_err(|e| if e == "gone" { "no-access".into() } else { e })?;
                say(self.admit(a)?)
            }
            Ask::SaveAccount(a) => {
                // Servers and sign-in stay as they were proven to work.
                let old = self.db().account(a.id)?;
                let id = self.db().save("account", a.id, &Account { name: a.name, signature: clean::outgoing(&a.signature), profile: a.profile, ..old })?;
                say(id)
            }
            Ask::RemoveAccount(id) => {
                let a = self.db().account(id)?;
                let shared: Vec<i64> = self.db().accounts()?.into_iter().filter(|s| s.owner == Some(id)).map(|s| s.id).collect();
                for i in shared.into_iter().chain([id]) {
                    if let Some(w) = self.hubs.lock().unwrap().remove(&i).and_then(|h| h.worker.lock().unwrap().take()) {
                        w.abort();
                    }
                    self.db().forget_account(i)?;
                }
                self.db().run("DELETE FROM faces", [])?;
                if a.owner.is_none() {
                    self.forget_token(&a);
                    self.tokens.lock().unwrap().remove(&Self::key(&a));
                    let (v, k) = (self.vault.clone(), Self::key(&a));
                    tokio::task::spawn_blocking(move || v.remove(&k)).await.map_err(oops)?;
                }
                self.emit(Event::Changed);
                say(())
            }
            Ask::SaveProfile(p) => say(self.db().save("profile", p.id, &p)?),
            Ask::RemoveProfile(id) => {
                let db = self.db();
                let all = db.things::<Profile>("profile")?;
                let Some(to) = all.iter().map(|p| p.0).find(|i| *i != id) else { return Err("last-profile".into()) };
                for a in db.accounts()?.into_iter().filter(|a| a.profile == id) {
                    db.save("account", a.id, &Account { profile: to, ..a })?;
                }
                say(db.drop_thing("profile", id)?)
            }
            Ask::SaveLabel(l) => {
                let db = self.db();
                if l.id != 0 {
                    db.run("UPDATE messages SET dirty = dirty | 8 WHERE id IN (SELECT message FROM labeled WHERE label = ?1)", [l.id])?;
                }
                say(db.save("label", l.id, &l)?)
            }
            Ask::RemoveLabel(id) => {
                let db = self.db();
                db.run("UPDATE messages SET dirty = dirty | 8 WHERE id IN (SELECT message FROM labeled WHERE label = ?1)", [id])?;
                db.run("DELETE FROM labeled WHERE label = ?1", [id])?;
                say(db.drop_thing("label", id)?)
            }
            Ask::Templates => say(named(self.db().things("template")?, |id, t: Template| Template { id, ..t })),
            Ask::SaveTemplate(t) => say(self.db().save("template", t.id, &Template { html: clean::outgoing(&t.html), ..t })?),
            Ask::RemoveTemplate(id) => say(self.db().drop_thing("template", id)?),
            Ask::Rules => say(named(self.db().things("rule")?, |id, r: Rule| Rule { id, ..r })),
            Ask::SaveRule(r) => say(self.db().save("rule", r.id, &r)?),
            Ask::RemoveRule(id) => say(self.db().drop_thing("rule", id)?),
            Ask::Drafts => {
                let mut all = named(self.db().things("draft")?, |id, d: Draft| Draft { id, ..d });
                all.sort_by_key(|d| -d.changed);
                say(all)
            }
            Ask::SaveDraft(d) => say(self.db().save("draft", d.id, &Draft { changed: now(), ..d })?),
            Ask::RemoveDraft(id) => say(self.db().drop_thing("draft", id)?),
            Ask::Send { draft, at } => {
                let id = self.queue(draft, at)?;
                self.emit(Event::Changed);
                say(id)
            }
            Ask::Outbox => say(self.db().outbox()?.into_iter().map(|o| o.0).collect::<Vec<_>>()),
            Ask::Unsend(id) => {
                let db = self.db();
                let d = db.outbox()?.into_iter().find(|o| o.0.id == id && o.1 == 0).ok_or("too-late")?.0.draft;
                db.run("DELETE FROM outbox WHERE id = ?1 AND state = 0", [id])?;
                let id = db.save("draft", 0, &Draft { changed: now(), ..d.clone() })?;
                say(Draft { id, ..d })
            }
            Ask::Retry(id) => {
                self.db().run("UPDATE outbox SET error = '', at = ?2 WHERE id = ?1 AND state = 0", [id, now()])?;
                say(())
            }
            Ask::People(t) => {
                let mut found = self.db().people(&t)?;
                let company = self.db().accounts()?.into_iter().find(|a| a.kind == Kind::Microsoft && a.owner.is_none());
                if let Some(a) = company.filter(|_| t.trim().chars().count() > 1 && found.len() < 6)
                    && let Ok(Ok(more)) = tokio::time::timeout(Duration::from_secs(3), graph::Graph::new(self, &a).colleagues(t.trim())).await
                {
                    for p in more {
                        if !found.iter().any(|f| f.email.eq_ignore_ascii_case(&p.email)) {
                            found.push(p);
                        }
                    }
                }
                say(found)
            }
            Ask::Attachments { text, sort, skip } => say(self.db().attachments(&text, sort, skip)?),
            Ask::Unsubscribe(id) => say(self.unsubscribe(id).await?),
            Ask::Away(id) => {
                let a = self.db().account(id)?;
                say(graph::Graph::new(self, &a).away().await?)
            }
            Ask::SetAway { account, away } => {
                let a = self.db().account(account)?;
                say(graph::Graph::new(self, &a).set_away(&away).await?)
            }
            Ask::Quote(id) => {
                let raw = self.db().raw_of(id)?.ok_or("offline")?;
                say(clean::quote(&raw))
            }
            Ask::Languages(pairs) => say(learn::to_get(&self.home, &pairs)),
            Ask::Learn(pairs) => {
                let _one = self.learning.lock().await;
                say(learn::get(&self.home, &pairs, |p| self.emit(Event::Learning(p))).await?)
            }
            Ask::Learned => say(learn::held(&self.home)),
            Ask::Forget => say(learn::forget(&self.home)?),
            Ask::SyncNow => {
                self.wake_all();
                say(())
            }
        }
    }
}
