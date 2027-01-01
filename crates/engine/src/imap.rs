//! Keeps one IMAP account and this computer the same.
use crate::{
    Engine, Hub,
    letter::Mail,
    net::{self, Wire},
    store::{self, Box_, Change, Res, Spot},
};
use async_imap::{Session, types::Flag};
use foldwing_shared::*;
use futures::TryStreamExt;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

type Line = Session<Wire>;
const ALL_FOLDERS: Duration = Duration::from_secs(300);

fn lost(e: async_imap::error::Error) -> String {
    log::info!("imap: {e}");
    match e {
        async_imap::error::Error::No(_) | async_imap::error::Error::Bad(_) => "refused".into(),
        _ => "offline".into(),
    }
}
/// A sleeping laptop leaves dead connections behind. Nothing waits for them longer than this.
async fn soon<T>(f: impl Future<Output = async_imap::error::Result<T>>) -> Res<T> {
    tokio::time::timeout(Duration::from_secs(180), f).await.map_err(|_| "offline")?.map_err(lost)
}
struct Bearer(Option<String>);
impl async_imap::Authenticator for Bearer {
    type Response = String;
    fn process(&mut self, _: &[u8]) -> String {
        self.0.take().unwrap_or_default()
    }
}
/// `secret` is the password, or the access token of a sign-in.
pub async fn connect(a: &Account, secret: &str) -> Res<Line> {
    let wire = net::imap(&a.imap).await?;
    let mut c = async_imap::Client::new(wire);
    let hello = async {
        // The greeting of the server comes first. After STARTTLS there is none.
        if a.imap.security != Security::StartTls {
            c.read_response().await.ok().flatten().ok_or("offline")?;
        }
        let r = if a.kind == Kind::Google {
            c.authenticate("XOAUTH2", Bearer(Some(format!("user={}\x01auth=Bearer {secret}\x01\x01", a.user)))).await
        } else {
            c.login(&a.user, secret).await
        };
        r.map_err(|(e, _)| match e {
            async_imap::error::Error::No(t) | async_imap::error::Error::Bad(t) => {
                log::info!("imap login: {t}");
                if a.kind == Kind::Google { "sign-in".into() } else { "password".to_string() }
            }
            e => lost(e),
        })
    };
    tokio::time::timeout(Duration::from_secs(40), hello).await.map_err(|_| "offline")?
}

/// Lasts until something breaks. The caller starts it again.
pub async fn keep(e: &Arc<Engine>, id: i64, hub: &Hub) -> Res<()> {
    let a = e.db().account(id)?;
    let secret = e.secret(&a).await?;
    let mut s = connect(&a, &secret).await?;
    let can = soon(s.capabilities()).await?;
    let (mv, condstore, idle, plus) = (can.has_str("MOVE"), can.has_str("CONDSTORE"), can.has_str("IDLE"), can.has_str("UIDPLUS"));
    drop(can);
    folders(e, &a, &mut s).await?;
    let mut w = Work { e, a, hub, s, mv, condstore, plus, sizes: HashMap::new() };
    let mut everything = Instant::now();
    loop {
        hub.busy(e, true);
        w.serve().await?;
        let mut touched = w.push().await?;
        touched.extend(hub.looks());
        let full = hub.everything() || Instant::now() >= everything;
        let mut changed = false;
        let boxes = e.db().boxes(id)?;
        for b in boxes {
            if full || b.role == Role::Inbox || touched.contains(&b.id) {
                changed |= w.sync(&b).await?;
                w.serve().await?;
            }
        }
        if full {
            everything = Instant::now() + ALL_FOLDERS;
        }
        if changed || !touched.is_empty() {
            e.emit(Event::Changed);
        }
        // What was moved twice in a row has its number now and can go on.
        if e.db().number("SELECT COUNT(*) FROM messages WHERE account = ?1 AND dirty <> 0 AND uid IS NOT NULL", [id])? > 0 {
            continue;
        }
        // The texts of older emails, a few at a time, so that the person's own wishes come in between.
        let since = e.since();
        // New emails are not kept waiting while thousands of older ones are fetched.
        let pause = everything.min(Instant::now() + Duration::from_secs(45));
        loop {
            let next = e.db().missing(id, since, 25)?;
            if next.is_empty() {
                break;
            }
            w.texts(next).await?;
            w.serve().await?;
            hub.left(e, id, since);
            if hub.called() || Instant::now() >= pause {
                break;
            }
        }
        if hub.called() || Instant::now() >= pause {
            hub.answered();
            continue;
        }
        hub.busy(e, false);
        let rest = everything.saturating_duration_since(Instant::now());
        if !idle {
            tokio::select! { _ = hub.wake.notified() => {}, _ = tokio::time::sleep(rest.min(Duration::from_secs(60))) => {} }
            hub.answered();
            continue;
        }
        let Some(inbox) = e.db().boxes(id)?.into_iter().find(|b| b.role == Role::Inbox) else { return Err("no-folder".into()) };
        let m = soon(w.s.select(&inbox.path)).await?;
        // Something may have come in while we looked elsewhere.
        if w.sizes.get(&inbox.id) != Some(&m.exists) || m.uid_next.is_some_and(|n| n != inbox.next) {
            tokio::time::sleep(Duration::from_millis(200)).await;
            continue;
        }
        let mut h = w.s.idle();
        soon(h.init()).await?;
        {
            let (news, _stop) = h.wait_with_timeout(rest.max(Duration::from_secs(1)));
            tokio::select! { r = news => { r.map_err(lost)?; }, _ = hub.wake.notified() => {} }
        }
        hub.answered();
        w.s = soon(h.done()).await?;
    }
}

/// Folder names travel in an old encoding of their own (RFC 3501, 5.1.3).
fn readable(s: &str) -> String {
    use base64::Engine;
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out += &rest[..i];
        let Some(j) = rest[i..].find('-') else { return s.into() };
        let code = &rest[i + 1..i + j];
        if code.is_empty() {
            out.push('&');
        } else {
            let config = base64::engine::GeneralPurposeConfig::new().with_encode_padding(false).with_decode_padding_mode(base64::engine::DecodePaddingMode::Indifferent).with_decode_allow_trailing_bits(true);
            let Ok(b) = base64::engine::GeneralPurpose::new(&base64::alphabet::STANDARD, config).decode(code.replace(',', "/")) else { return s.into() };
            out += &String::from_utf16_lossy(&b.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect::<Vec<_>>());
        }
        rest = &rest[i + j + 1..];
    }
    out + rest
}
/// Servers that do not say what a folder is for still use these names.
fn guess(name: &str) -> Role {
    match name.to_lowercase().as_str() {
        "sent" | "sent items" | "sent mail" | "sent messages" | "gesendet" | "gesendete objekte" | "enviados" | "elementos enviados" | "itens enviados" | "envoyés" | "éléments envoyés" | "posta inviata" | "inviati" | "المرسلة" | "البريد المرسل" => Role::Sent,
        "drafts" | "entwürfe" | "borradores" | "rascunhos" | "brouillons" | "bozze" | "المسودات" => Role::Drafts,
        "trash" | "deleted items" | "deleted messages" | "bin" | "papierkorb" | "gelöschte objekte" | "papelera" | "lixeira" | "itens excluídos" | "corbeille" | "cestino" | "المهملات" | "سلة المهملات" => Role::Trash,
        "junk" | "spam" | "junk email" | "junk e-mail" | "bulk mail" | "correo no deseado" | "lixo eletrônico" | "indésirables" | "posta indesiderata" | "البريد العشوائي" => Role::Junk,
        "archive" | "archives" | "archiv" | "archivo" | "arquivo" | "archivio" | "الأرشيف" => Role::Archive,
        _ => Role::Normal,
    }
}
async fn folders(e: &Engine, a: &Account, s: &mut Line) -> Res<()> {
    use async_imap::types::NameAttribute as N;
    for again in [true, false] {
        let names: Vec<_> = soon(async { s.list(Some(""), Some("*")).await?.try_collect().await }).await?;
        let mut list: Vec<(String, String, Role)> = vec![];
        let mut sep = "/".to_string();
        for n in &names {
            sep = n.delimiter().unwrap_or("/").into();
            if n.attributes().iter().any(|x| matches!(x, N::NoSelect) || matches!(x, N::Extension(t) if t.eq_ignore_ascii_case("\\NonExistent") || t.eq_ignore_ascii_case("\\Important"))) {
                continue;
            }
            let name = readable(n.name());
            let short = name.rsplit(sep.as_str()).next().unwrap_or(&name).to_string();
            let role = n.attributes().iter().find_map(|x| {
                Some(match x {
                    N::All => Role::All,
                    N::Archive => Role::Archive,
                    N::Drafts => Role::Drafts,
                    N::Junk => Role::Junk,
                    N::Sent => Role::Sent,
                    N::Trash => Role::Trash,
                    _ => return None,
                })
            });
            // Gmail's "Starred" only repeats other emails.
            if n.attributes().iter().any(|x| matches!(x, N::Flagged)) {
                continue;
            }
            let role = if name.eq_ignore_ascii_case("INBOX") { Role::Inbox } else { role.unwrap_or(Role::Normal) };
            let nice = name.strip_prefix(&format!("INBOX{sep}")).or(name.strip_prefix("[Gmail]/")).unwrap_or(&name).replace(&sep, " / ");
            list.push((n.name().into(), if role == Role::Normal { nice } else { short }, role));
        }
        for i in 0..list.len() {
            let r = guess(&list[i].1);
            if list[i].2 == Role::Normal && r != Role::Normal && !list.iter().any(|l| l.2 == r) {
                list[i].2 = r;
            }
        }
        // Each job has one folder.
        for r in &Role::EVERY[1..] {
            for l in list.iter_mut().filter(|l| l.2 == *r).skip(1) {
                l.2 = Role::Normal;
            }
        }
        let has = |r: Role| list.iter().any(|l| l.2 == r);
        let prefix = if list.iter().any(|l| l.0.starts_with(&format!("INBOX{sep}"))) { format!("INBOX{sep}") } else { String::new() };
        let mut need = vec![];
        if !has(Role::Archive) && !has(Role::All) {
            need.push("Archive");
        }
        if !has(Role::Trash) {
            need.push("Trash");
        }
        if need.is_empty() || !again {
            return e.db().set_boxes(a.id, &list);
        }
        for n in need {
            if soon(s.create(format!("{prefix}{n}"))).await.is_ok() {
                let _ = soon(s.subscribe(format!("{prefix}{n}"))).await;
            }
        }
    }
    Ok(())
}
/// A label as a keyword that every server accepts.
fn keyword(name: &str) -> String {
    name.bytes().fold("fw-".into(), |s, b| if b.is_ascii_alphanumeric() { s + &(b as char).to_string() } else { s + &format!("+{b:02X}") })
}
fn label(keyword: &str) -> Option<String> {
    let k = keyword.strip_prefix("fw-").or(keyword.strip_prefix("FW-"))?;
    let (mut b, mut i) = (vec![], k.as_bytes());
    while let Some((&c, r)) = i.split_first() {
        if c == b'+' && r.len() >= 2 {
            b.push(u8::from_str_radix(std::str::from_utf8(&r[..2]).ok()?, 16).ok()?);
            i = &r[2..];
        } else {
            b.push(c);
            i = r;
        }
    }
    String::from_utf8(b).ok().filter(|s| !s.is_empty())
}
/// 1,2,3,7 becomes 1:3,7.
fn set(uids: &[u32]) -> String {
    let mut u = uids.to_vec();
    u.sort();
    u.dedup();
    let mut out: Vec<(u32, u32)> = vec![];
    for n in u {
        match out.last_mut() {
            Some(l) if l.1 + 1 == n => l.1 = n,
            _ => out.push((n, n)),
        }
    }
    out.iter().map(|(a, b)| if a == b { a.to_string() } else { format!("{a}:{b}") }).collect::<Vec<_>>().join(",")
}

struct Work<'a> {
    e: &'a Arc<Engine>,
    a: Account,
    hub: &'a Hub,
    s: Line,
    mv: bool,
    condstore: bool,
    plus: bool,
    /// How many emails each folder had when we last looked.
    sizes: HashMap<i64, u32>,
}
impl Work<'_> {
    /// Emails the person is waiting for right now.
    async fn serve(&mut self) -> Res<()> {
        for id in self.hub.wishes() {
            let row = self.e.db().one("SELECT id, sfolder, uid, remote, size FROM messages WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get::<_, i64>(4)? as u64)))?;
            if let Some(row) = row {
                self.texts(vec![row]).await?;
                self.e.emit(Event::Changed);
            }
        }
        Ok(())
    }
    async fn texts(&mut self, rows: Vec<(i64, i64, Option<u32>, Option<String>, u64)>) -> Res<()> {
        // One folder at a time, and not too much at once.
        let Some(folder) = rows.first().map(|r| r.1) else { return Ok(()) };
        let mut sum = 0;
        let rows: Vec<_> = rows.into_iter().filter(|r| r.1 == folder && r.2.is_some()).take_while(|r| { let go = sum == 0 || sum + r.4 < 4 << 20; sum += r.4; go }).collect();
        let Some(path) = self.path(folder)? else { return Ok(()) };
        soon(self.s.examine(&path)).await?;
        let uids: Vec<u32> = rows.iter().filter_map(|r| r.2).collect();
        let got: Vec<_> = soon(async { self.s.uid_fetch(set(&uids), "(UID BODY.PEEK[])").await?.try_collect().await }).await?;
        let db = self.e.db();
        for r in &rows {
            match got.iter().find(|f| f.uid == r.2).and_then(|f| f.body()) {
                Some(raw) => db.keep_raw(r.0, raw)?,
                None => drop(db.run("UPDATE messages SET tries = tries + 1 WHERE id = ?1", [r.0])?),
            }
        }
        Ok(())
    }
    fn path(&self, folder: i64) -> Res<Option<String>> {
        self.e.db().one("SELECT path FROM folders WHERE id = ?1", [folder], |r| r.get(0))
    }
    /// Tells the server what the person did. Returns the folders this touched.
    async fn push(&mut self) -> Res<HashSet<i64>> {
        let mut touched = HashSet::new();
        let all: Vec<Change> = self.e.db().changes(self.a.id)?;
        let mut by: HashMap<i64, Vec<Change>> = HashMap::new();
        for c in all {
            // One that was just moved has no number yet. Looking into its folder finds it.
            if c.uid.is_none() {
                touched.insert(c.sfolder);
            } else {
                by.entry(c.sfolder).or_default().push(c);
            }
        }
        for (folder, list) in by {
            let Some(path) = self.path(folder)? else { continue };
            let m = soon(self.s.select(&path)).await?;
            let may = m.permanent_flags.contains(&Flag::MayCreate);
            touched.insert(folder);
            for (flag, get) in [("\\Seen", (|c: &Change| c.seen) as fn(&Change) -> bool), ("\\Flagged", |c| c.pinned)] {
                for on in [true, false] {
                    let u: Vec<u32> = list.iter().filter(|c| c.dirty & store::FLAGS != 0 && get(c) == on).filter_map(|c| c.uid).collect();
                    self.mark(&u, &format!("{}FLAGS.SILENT ({flag})", if on { "+" } else { "-" })).await?;
                }
            }
            for c in list.iter().filter(|c| c.dirty & store::FLAGS != 0) {
                self.e.db().told(c, store::FLAGS)?;
            }
            for c in list.iter().filter(|c| c.dirty & store::LABELS != 0) {
                let all = self.e.db().labels()?;
                let have = self.e.db().labels_of(c.id)?;
                if may {
                    for (sign, on) in [("+", true), ("-", false)] {
                        let k: Vec<String> = all.iter().filter(|l| have.contains(&l.id) == on).map(|l| keyword(&l.name)).collect();
                        if !k.is_empty() {
                            self.mark(&[c.uid.unwrap_or(0)], &format!("{sign}FLAGS.SILENT ({})", k.join(" "))).await?;
                        }
                    }
                }
                self.e.db().told_labels(c.id, &have)?;
            }
            let erase: Vec<&Change> = list.iter().filter(|c| c.dirty & store::ERASE != 0).collect();
            if !erase.is_empty() {
                let u: Vec<u32> = erase.iter().filter_map(|c| c.uid).collect();
                self.erase(&u).await?;
                for c in erase {
                    self.e.db().told(c, store::ERASE)?;
                }
            }
            let mut to: HashMap<i64, Vec<&Change>> = HashMap::new();
            for c in list.iter().filter(|c| c.dirty & store::MOVE != 0 && c.dirty & store::ERASE == 0) {
                to.entry(c.folder).or_default().push(c);
            }
            for (f, list) in to {
                let Some(target) = self.path(f)? else { continue };
                let u: Vec<u32> = list.iter().filter_map(|c| c.uid).collect();
                if self.mv {
                    soon(self.s.uid_mv(set(&u), &target)).await?;
                } else {
                    soon(self.s.uid_copy(set(&u), &target)).await?;
                    self.erase(&u).await?;
                }
                for c in list {
                    self.e.db().told(c, store::MOVE)?;
                }
                touched.insert(f);
            }
        }
        Ok(touched)
    }
    async fn mark(&mut self, uids: &[u32], what: &str) -> Res<()> {
        if !uids.is_empty() {
            let _: Vec<_> = soon(async { self.s.uid_store(set(uids), what).await?.try_collect().await }).await?;
        }
        Ok(())
    }
    async fn erase(&mut self, uids: &[u32]) -> Res<()> {
        self.mark(uids, "+FLAGS.SILENT (\\Deleted)").await?;
        // Without UIDPLUS a plain EXPUNGE would also remove what another program has marked. Then the mark is enough.
        if self.plus {
            let _: Vec<_> = soon(async { self.s.uid_expunge(set(uids)).await?.try_collect().await }).await?;
        }
        Ok(())
    }

    async fn sync(&mut self, b: &Box_) -> Res<bool> {
        let m = match soon(async { if self.condstore { self.s.select_condstore(&b.path).await } else { self.s.select(&b.path).await } }).await {
            Ok(m) => m,
            // A folder that was removed or is closed to us does not stop the others.
            Err(e) if e == "refused" => return Ok(false),
            Err(e) => return Err(e),
        };
        let id = b.id;
        let may = m.permanent_flags.contains(&Flag::MayCreate);
        let validity = m.uid_validity.unwrap_or(1);
        let modseq = m.highest_modseq.unwrap_or(0);
        let mut changed = false;
        if b.validity != 0 && b.validity != validity {
            // The server numbered this folder anew, so our numbers mean nothing now.
            self.e.db().run("UPDATE messages SET uid = NULL WHERE sfolder = ?1", [id])?;
        }
        let (count, homeless) = {
            let db = self.e.db();
            (db.number("SELECT COUNT(uid) FROM messages WHERE sfolder = ?1", [id])?, db.number("SELECT COUNT(*) FROM messages WHERE sfolder = ?1 AND uid IS NULL", [id])?)
        };
        let calm = b.synced && b.validity == validity && homeless == 0 && (count == m.exists as i64 || self.sizes.get(&id) == Some(&m.exists));
        self.sizes.insert(id, m.exists);
        if calm && modseq != 0 && modseq == b.modseq && m.uid_next == Some(b.next) {
            return Ok(false);
        }
        // Only what changed, if the server can tell. Otherwise the flags of everything.
        let part = calm && modseq != 0 && b.modseq != 0 && m.uid_next == Some(b.next);
        let got: Vec<_> = if m.exists == 0 {
            vec![]
        } else {
            let query = if part { format!("(UID FLAGS) (CHANGEDSINCE {})", b.modseq) } else { "(UID FLAGS)".into() };
            soon(async { self.s.uid_fetch("1:*", query).await?.try_collect().await }).await?
        };
        let mut fresh = vec![];
        {
            let db = self.e.db();
            let have: HashSet<u32> = db.all("SELECT uid FROM messages WHERE sfolder = ?1 AND uid IS NOT NULL", [id], |r| r.get(0))?.into_iter().collect();
            let mut there = HashSet::new();
            db.whole(|| {
                for f in &got {
                    let Some(uid) = f.uid else { continue };
                    let flags: Vec<Flag> = f.flags().collect();
                    if flags.contains(&Flag::Deleted) && b.role != Role::Trash {
                        continue;
                    }
                    there.insert(uid);
                    if have.contains(&uid) {
                        let labels: Option<Vec<i64>> = if may { Some(flags.iter().filter_map(|f| if let Flag::Custom(k) = f { label(k) } else { None }).map(|n| db.label(&n)).collect::<Res<_>>()?) } else { None };
                        changed |= db.flags(id, uid, flags.contains(&Flag::Seen), flags.contains(&Flag::Flagged), labels.as_deref())?;
                    } else {
                        fresh.push(uid);
                    }
                }
                if !part {
                    for gone in have.difference(&there) {
                        db.run("DELETE FROM messages WHERE sfolder = ?1 AND uid = ?2", rusqlite::params![id, gone])?;
                        changed = true;
                    }
                }
                Ok(())
            })?;
        }
        fresh.sort_by(|a, b| b.cmp(a));
        let news = self.headers(b, &fresh, may).await?;
        changed |= !fresh.is_empty();
        {
            let db = self.e.db();
            // Ours are found again by now. What is left is a copy the server already had, or is gone.
            db.run("DELETE FROM messages WHERE sfolder = ?1 AND uid IS NULL AND dirty = 0", [id])?;
            db.run("UPDATE folders SET validity = ?2, next = ?3, modseq = ?4, synced = 1 WHERE id = ?1", rusqlite::params![id, validity, m.uid_next.unwrap_or(0), modseq as i64])?;
        }
        if b.synced && b.role == Role::Inbox && !news.is_empty() {
            let rows: Vec<_> = self.e.db().missing(self.a.id, 0, 500)?.into_iter().filter(|r| news.contains(&r.0)).collect();
            self.texts(rows).await?;
            self.e.arrived(&self.a, &news)?;
        } else if self.e.answered()? {
            changed = true;
        }
        Ok(changed)
    }
    async fn headers(&mut self, b: &Box_, uids: &[u32], may: bool) -> Res<Vec<i64>> {
        let mut news = vec![];
        for (i, chunk) in uids.chunks(200).enumerate() {
            let got: Vec<_> = soon(async { self.s.uid_fetch(set(chunk), "(UID FLAGS INTERNALDATE RFC822.SIZE BODY.PEEK[HEADER])").await?.try_collect().await }).await?;
            {
                let db = self.e.db();
                db.whole(|| {
                    for f in &got {
                        let (Some(uid), Some(head)) = (f.uid, f.header()) else { continue };
                        let mut mail = Mail::read(head);
                        // The server's own date cannot be forged, and some emails have none.
                        if let Some(d) = f.internal_date() {
                            let d = d.timestamp();
                            if mail.date == 0 || mail.date > d + DAY {
                                mail.date = d;
                            }
                        }
                        let flags: Vec<Flag> = f.flags().collect();
                        if let Some(id) = db.add(&self.a, b.id, &Spot::Uid(uid), flags.contains(&Flag::Seen), flags.contains(&Flag::Flagged), f.size.unwrap_or(0) as u64, &mail)? {
                            if may {
                                for n in flags.iter().filter_map(|f| if let Flag::Custom(k) = f { label(k) } else { None }) {
                                    db.run("INSERT OR IGNORE INTO labeled VALUES (?1, ?2)", [id, db.label(&n)?])?;
                                }
                            }
                            news.push(id);
                        }
                    }
                    Ok(())
                })?;
            }
            if i % 5 == 0 {
                self.e.emit(Event::Changed);
                self.serve().await?;
                // `serve` may have opened another folder.
                soon(self.s.examine(&b.path)).await?;
            }
        }
        Ok(news)
    }
}
/// Keeps a copy of a sent email on the server.
pub async fn file_away(e: &Engine, a: &Account, raw: &[u8]) -> Res<()> {
    let Some(path) = e.db().one("SELECT path FROM folders WHERE account = ?1 AND role = 2", [a.id], |r| r.get::<_, String>(0))? else { return Ok(()) };
    let secret = e.secret(a).await?;
    let mut s = connect(a, &secret).await?;
    soon(s.append(&path, Some("(\\Seen)"), None, raw)).await?;
    let _ = soon(s.logout()).await;
    Ok(())
}

#[test]
fn names_and_numbers() {
    assert_eq!(readable("&BicGRAYjBjEGNAZKBkE-"), "الأرشيف");
    assert_eq!(readable("Entw&APw-rfe & Co"), "Entw&APw-rfe & Co");
    assert_eq!(readable("Entw&APw-rfe"), "Entwürfe");
    assert_eq!(readable("A &- B"), "A & B");
    assert_eq!(set(&[7, 3, 1, 2]), "1:3,7");
    assert_eq!(label(&keyword("عمل & work")).as_deref(), Some("عمل & work"));
}
