//! The mail kept on this computer, in one SQLite file. Passwords never come here, see `vault`.
use crate::{letter::Mail, sort};
use foldwing_shared::*;
use rusqlite::{Connection, OptionalExtension, Row as Sql, params, params_from_iter};
use serde::{Serialize, de::DeserializeOwned};

pub type Res<T> = Result<T, String>;
/// Turns any error into a code for the interface. The details go to the log only.
pub fn oops(e: impl std::fmt::Display) -> String {
    log::warn!("{e}");
    "unknown".into()
}

const TABLES: &str = "
CREATE TABLE IF NOT EXISTS things(id INTEGER PRIMARY KEY AUTOINCREMENT, kind TEXT, json TEXT);
CREATE INDEX IF NOT EXISTS things_kind ON things(kind);
CREATE TABLE IF NOT EXISTS folders(
  id INTEGER PRIMARY KEY, account INT, path TEXT, name TEXT, role INT DEFAULT 0,
  validity INT DEFAULT 0, next INT DEFAULT 0, modseq INT DEFAULT 0, delta TEXT DEFAULT '', synced INT DEFAULT 0,
  UNIQUE(account, path));
-- `folder` is where the person sees the email. `sfolder` and `uid` or `remote` are where the server has it.
-- `dirty` says what the server does not know yet, see the constants in this file.
CREATE TABLE IF NOT EXISTS messages(
  id INTEGER PRIMARY KEY AUTOINCREMENT, account INT, folder INT, sfolder INT, uid INT, remote TEXT,
  msgid TEXT, thread INT, date INT, name TEXT, addr TEXT, recipients TEXT, subject TEXT, snippet TEXT DEFAULT '',
  seen INT, pinned INT, size INT, files INT DEFAULT 0, grp INT DEFAULT 0, mine INT DEFAULT 0, ready INT DEFAULT 0,
  snooze INT DEFAULT 0, dirty INT DEFAULT 0, tries INT DEFAULT 0,
  UNIQUE(sfolder, uid), UNIQUE(account, remote));
CREATE INDEX IF NOT EXISTS by_folder ON messages(folder, thread, date);
CREATE INDEX IF NOT EXISTS by_thread ON messages(thread);
CREATE INDEX IF NOT EXISTS by_msgid ON messages(account, msgid);
CREATE INDEX IF NOT EXISTS by_dirty ON messages(account) WHERE dirty <> 0;
CREATE INDEX IF NOT EXISTS by_ready ON messages(account, ready, date);
CREATE INDEX IF NOT EXISTS by_snooze ON messages(snooze) WHERE snooze <> 0;
CREATE TABLE IF NOT EXISTS raw(account INT, msgid TEXT, data BLOB, PRIMARY KEY(account, msgid));
CREATE TABLE IF NOT EXISTS refs(account INT, msgid TEXT, thread INT, PRIMARY KEY(account, msgid)) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS refs_thread ON refs(thread);
CREATE TABLE IF NOT EXISTS files(id INTEGER PRIMARY KEY, message INT, part INT, name TEXT, mime TEXT, size INT, sort INT);
CREATE INDEX IF NOT EXISTS files_message ON files(message);
CREATE TABLE IF NOT EXISTS labeled(message INT, label INT, PRIMARY KEY(message, label)) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS labeled_label ON labeled(label);
CREATE TABLE IF NOT EXISTS people(addr TEXT PRIMARY KEY, name TEXT, written INT DEFAULT 0, seen INT DEFAULT 0, last INT, grp INT);
CREATE TABLE IF NOT EXISTS faces(key TEXT PRIMARY KEY, mime TEXT, data BLOB, due INT);
CREATE TABLE IF NOT EXISTS outbox(id INTEGER PRIMARY KEY, json TEXT, at INT, state INT DEFAULT 0, error TEXT DEFAULT '', raw BLOB, msgid TEXT);
CREATE TABLE IF NOT EXISTS follow(thread INTEGER PRIMARY KEY, since INT, last INT, due INT, told INT DEFAULT 0);
CREATE VIRTUAL TABLE IF NOT EXISTS words USING fts5(sender, recipients, subject, body, files, content='', contentless_delete=1, prefix='2 3', tokenize='unicode61 remove_diacritics 2');
CREATE TRIGGER IF NOT EXISTS gone AFTER DELETE ON messages BEGIN
  DELETE FROM words WHERE rowid = old.id;
  DELETE FROM files WHERE message = old.id;
  DELETE FROM labeled WHERE message = old.id;
END;
";
pub const FLAGS: i64 = 1;
pub const MOVE: i64 = 2;
pub const ERASE: i64 = 4;
pub const LABELS: i64 = 8;

/// A folder with what sync remembers about it.
#[derive(Clone, Debug, Default)]
pub struct Box_ {
    pub id: i64,
    pub path: String,
    pub role: Role,
    pub validity: u32,
    pub next: u32,
    pub modseq: u64,
    pub delta: String,
    pub synced: bool,
}
/// A change the server has to hear about.
#[derive(Clone, Debug)]
pub struct Change {
    pub id: i64,
    pub dirty: i64,
    pub folder: i64,
    pub sfolder: i64,
    pub uid: Option<u32>,
    pub remote: Option<String>,
    pub seen: bool,
    pub pinned: bool,
}
/// Where the server has an email.
#[derive(Clone, Debug)]
pub enum Spot {
    Uid(u32),
    Remote(String),
    Unknown,
}

pub struct Store(pub Connection);
impl Store {
    pub fn open(file: &std::path::Path) -> Res<Store> {
        let c = Connection::open(file).map_err(oops)?;
        c.pragma_update(None, "journal_mode", "WAL").map_err(oops)?;
        c.pragma_update(None, "synchronous", "NORMAL").map_err(oops)?;
        // Deleted mail is overwritten, not only forgotten.
        c.pragma_update(None, "secure_delete", "FAST").map_err(oops)?;
        c.execute_batch(TABLES).map_err(oops)?;
        c.set_prepared_statement_cache_capacity(64);
        let s = Store(c);
        // An email that was being sent when the app stopped may have left. Sending it twice would be worse than asking.
        s.run("UPDATE outbox SET state = 0, error = 'unsure' WHERE state = 1", [])?;
        s.run("DELETE FROM raw WHERE NOT EXISTS (SELECT 1 FROM messages m WHERE m.account = raw.account AND m.msgid = raw.msgid)", [])?;
        Ok(s)
    }
    pub fn run(&self, sql: &str, p: impl rusqlite::Params) -> Res<usize> {
        self.0.prepare_cached(sql).and_then(|mut s| s.execute(p)).map_err(oops)
    }
    pub fn all<T>(&self, sql: &str, p: impl rusqlite::Params, f: impl FnMut(&Sql) -> rusqlite::Result<T>) -> Res<Vec<T>> {
        let mut s = self.0.prepare_cached(sql).map_err(oops)?;
        s.query_map(p, f).and_then(|r| r.collect()).map_err(oops)
    }
    pub fn one<T>(&self, sql: &str, p: impl rusqlite::Params, f: impl FnOnce(&Sql) -> rusqlite::Result<T>) -> Res<Option<T>> {
        self.0.prepare_cached(sql).and_then(|mut s| s.query_row(p, f).optional()).map_err(oops)
    }
    pub fn number(&self, sql: &str, p: impl rusqlite::Params) -> Res<i64> {
        Ok(self.one(sql, p, |r| r.get::<_, Option<i64>>(0))?.flatten().unwrap_or(0))
    }
    /// Does all of it or nothing.
    pub fn whole<T>(&self, f: impl FnOnce() -> Res<T>) -> Res<T> {
        self.0.execute_batch("SAVEPOINT whole").map_err(oops)?;
        let r = f();
        let end = if r.is_ok() { "RELEASE whole" } else { "ROLLBACK TO whole; RELEASE whole" };
        self.0.execute_batch(end).map_err(oops)?;
        r
    }

    // Accounts, profiles, labels, templates, rules, drafts and settings are small, so they are kept as JSON.
    pub fn things<T: DeserializeOwned>(&self, kind: &str) -> Res<Vec<(i64, T)>> {
        let rows = self.all("SELECT id, json FROM things WHERE kind = ?1 ORDER BY id", [kind], |r| Ok((r.get(0)?, r.get::<_, String>(1)?)))?;
        Ok(rows.into_iter().filter_map(|(id, j)| Some((id, serde_json::from_str(&j).ok()?))).collect())
    }
    /// Id 0 makes a new one.
    pub fn save(&self, kind: &str, id: i64, thing: &impl Serialize) -> Res<i64> {
        let json = serde_json::to_string(thing).map_err(oops)?;
        if id == 0 {
            self.run("INSERT INTO things(kind, json) VALUES (?1, ?2)", [kind, &json])?;
            return Ok(self.0.last_insert_rowid());
        }
        self.run("UPDATE things SET json = ?2 WHERE id = ?1", params![id, json])?;
        Ok(id)
    }
    pub fn drop_thing(&self, kind: &str, id: i64) -> Res<()> {
        self.run("DELETE FROM things WHERE id = ?1 AND kind = ?2", params![id, kind]).map(|_| ())
    }
    pub fn settings(&self) -> Settings {
        self.things("settings").ok().and_then(|v| v.into_iter().next()).map(|v| v.1).unwrap_or_default()
    }
    pub fn save_settings(&self, s: &Settings) -> Res<()> {
        let id = self.things::<Settings>("settings")?.first().map_or(0, |v| v.0);
        self.save("settings", id, s).map(|_| ())
    }
    pub fn accounts(&self) -> Res<Vec<Account>> {
        Ok(self.things("account")?.into_iter().map(|(id, a)| Account { id, ..a }).collect())
    }
    pub fn account(&self, id: i64) -> Res<Account> {
        self.accounts()?.into_iter().find(|a| a.id == id).ok_or("no-account".into())
    }
    pub fn labels(&self) -> Res<Vec<Label>> {
        Ok(self.things("label")?.into_iter().map(|(id, l)| Label { id, ..l }).collect())
    }
    /// The label with this name, made if it is new.
    pub fn label(&self, name: &str) -> Res<i64> {
        let all = self.labels()?;
        match all.iter().find(|l| l.name == name) {
            Some(l) => Ok(l.id),
            None => self.save("label", 0, &Label { id: 0, name: name.into(), color: ACCENTS[all.len() % ACCENTS.len()].into() }),
        }
    }
    pub fn forget_account(&self, id: i64) -> Res<()> {
        self.whole(|| {
            self.run("DELETE FROM follow WHERE thread IN (SELECT thread FROM messages WHERE account = ?1)", [id])?;
            for t in ["messages", "raw", "refs", "folders"] {
                self.run(&format!("DELETE FROM {t} WHERE account = ?1"), [id])?;
            }
            for (o, d) in self.things::<Draft>("draft")? {
                if d.account == id {
                    self.drop_thing("draft", o)?;
                }
            }
            self.run("DELETE FROM outbox WHERE json_extract(json, '$.account') = ?1", [id])?;
            self.drop_thing("account", id)
        })
    }

    pub fn boxes(&self, account: i64) -> Res<Vec<Box_>> {
        self.all("SELECT id, path, role, validity, next, modseq, delta, synced FROM folders WHERE account = ?1 ORDER BY CASE role WHEN 1 THEN 0 WHEN 2 THEN 1 WHEN 7 THEN 9 WHEN 5 THEN 8 WHEN 6 THEN 8 ELSE 2 END, id", [account], |r| {
            Ok(Box_ { id: r.get(0)?, path: r.get(1)?, role: Role::EVERY[r.get::<_, i64>(2)? as usize & 7], validity: r.get(3)?, next: r.get(4)?, modseq: r.get::<_, i64>(5)? as u64, delta: r.get(6)?, synced: r.get(7)? })
        })
    }
    /// Takes over the server's list of folders: path, name and role. Says whether something is new.
    pub fn set_boxes(&self, account: i64, list: &[(String, String, Role)]) -> Res<bool> {
        self.whole(|| {
            let mut new = false;
            for (path, name, role) in list {
                new |= self.run("INSERT INTO folders(account, path, name, role) VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO UPDATE SET name = ?3, role = ?4 WHERE name <> ?3 OR role <> ?4", params![account, path, name, *role as i64])? > 0;
            }
            for b in self.boxes(account)? {
                if !list.iter().any(|l| l.0 == b.path) {
                    self.run("DELETE FROM messages WHERE sfolder = ?1", [b.id])?;
                    self.run("DELETE FROM folders WHERE id = ?1", [b.id])?;
                    new = true;
                }
            }
            Ok(new)
        })
    }
    pub fn folders(&self) -> Res<Vec<Folder>> {
        self.all("SELECT f.id, f.account, f.name, f.role, (SELECT COUNT(DISTINCT thread) FROM messages WHERE folder = f.id AND seen = 0 AND dirty & 4 = 0 AND snooze <= CAST(strftime('%s') AS INT)) FROM folders f ORDER BY f.account, f.name COLLATE NOCASE", [], |r| {
            Ok(Folder { id: r.get(0)?, account: r.get(1)?, name: r.get(2)?, role: Role::EVERY[r.get::<_, i64>(3)? as usize & 7], unread: r.get(4)? })
        })
    }
    fn role(&self, folder: i64) -> Res<Role> {
        Ok(Role::EVERY[self.one("SELECT role FROM folders WHERE id = ?1", [folder], |r| r.get::<_, i64>(0))?.unwrap_or(0) as usize & 7])
    }
    pub fn folder_of(&self, account: i64, role: Role) -> Res<Option<i64>> {
        self.one("SELECT id FROM folders WHERE account = ?1 AND role = ?2", params![account, role as i64], |r| r.get(0))
    }

    /// Finds the conversation an email belongs to, and joins conversations that turn out to be one.
    fn thread(&self, account: i64, mail: &Mail) -> Res<i64> {
        let mut keys: Vec<&str> = mail.refs.iter().map(|s| s.as_str()).collect();
        keys.push(&mail.msgid);
        let mut found = vec![];
        for k in &keys {
            if let Some(t) = self.one("SELECT thread FROM refs WHERE account = ?1 AND msgid = ?2", params![account, k], |r| r.get::<_, i64>(0))?
                && !found.contains(&t)
            {
                found.push(t);
            }
        }
        let t = match found.iter().min() {
            Some(t) => *t,
            None => self.number("SELECT MAX(thread) FROM refs", [])?.max(self.number("SELECT MAX(thread) FROM messages", [])?) + 1,
        };
        for o in found.into_iter().filter(|o| *o != t) {
            self.run("UPDATE messages SET thread = ?1 WHERE thread = ?2", [t, o])?;
            self.run("UPDATE refs SET thread = ?1 WHERE thread = ?2", [t, o])?;
            self.run("UPDATE OR IGNORE follow SET thread = ?1 WHERE thread = ?2", [t, o])?;
        }
        for k in keys {
            self.run("INSERT OR IGNORE INTO refs VALUES (?1, ?2, ?3)", params![account, k, t])?;
        }
        Ok(t)
    }

    /// Adds an email the server has. Returns its id if it is new to us.
    pub fn add(&self, account: &Account, folder: i64, spot: &Spot, seen: bool, pinned: bool, size: u64, mail: &Mail) -> Res<Option<i64>> {
        let (uid, remote) = match spot {
            Spot::Uid(u) => (Some(*u), None),
            Spot::Remote(r) => (None, Some(r)),
            Spot::Unknown => (None, None),
        };
        // One we moved ourselves comes back with a new number.
        if uid.is_some()
            && let Some(id) = self.one("SELECT id FROM messages WHERE sfolder = ?1 AND uid IS NULL AND msgid = ?2 AND account = ?3", params![folder, mail.msgid, account.id], |r| r.get::<_, i64>(0))?
        {
            self.run("UPDATE messages SET uid = ?1 WHERE id = ?2", params![uid, id])?;
            return Ok(None);
        }
        let mine = mail.from.email.eq_ignore_ascii_case(&account.email);
        let thread = self.thread(account.id, mail)?;
        let names: Vec<String> = mail.to.iter().chain(&mail.cc).map(|p| format!("{} {}", p.name, p.email)).collect();
        let own = self.one("SELECT grp FROM people WHERE addr = ?1", [&mail.from.email], |r| r.get::<_, Option<i64>>(0))?.flatten();
        let added = self.run(
            "INSERT OR IGNORE INTO messages(account, folder, sfolder, uid, remote, msgid, thread, date, name, addr, recipients, subject, snippet, seen, pinned, size, files, grp, mine)
             VALUES (?1, ?2, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18)",
            params![account.id, folder, uid, remote, mail.msgid, thread, mail.date, mail.from.name, mail.from.email, names.join("\n"), mail.subject, mail.snippet, seen, pinned, size as i64, mail.files.iter().any(|f| !f.inline), own.unwrap_or(mail.group as i64), mine],
        )?;
        if added == 0 {
            return Ok(None);
        }
        let id = self.0.last_insert_rowid();
        // Gmail shows one email in several folders. Its text is stored once.
        let twin = self.one("SELECT 1 FROM raw WHERE account = ?1 AND msgid = ?2", params![account.id, mail.msgid], |_| Ok(()))?.is_some();
        self.words(id, mail)?;
        if twin && let Some(raw) = self.raw(account.id, &mail.msgid)? {
            self.fill(id, &Mail::read(&raw))?;
        }
        if mine {
            for p in mail.to.iter().chain(&mail.cc) {
                self.know(p, mail.date, true)?;
            }
        } else if mail.group == Group::People {
            self.know(&mail.from, mail.date, false)?;
        }
        Ok(Some(id))
    }
    /// Adds an email we have just sent. Sync finds its number on the server later.
    pub fn add_moving(&self, account: &Account, folder: i64, size: u64, mail: &Mail) -> Res<Option<i64>> {
        self.add(account, folder, &Spot::Unknown, true, false, size, mail)
    }
    fn know(&self, p: &Person, date: i64, written: bool) -> Res<()> {
        self.run(
            "INSERT INTO people(addr, name, written, seen, last) VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT DO UPDATE SET written = written + ?3, seen = seen + ?4, name = CASE WHEN ?2 <> '' AND (?5 >= last OR name = '') THEN ?2 ELSE name END, last = MAX(last, ?5)",
            params![p.email.to_lowercase(), p.name, written, !written, date],
        )
        .map(|_| ())
    }
    fn words(&self, id: i64, mail: &Mail) -> Res<()> {
        let list = |v: &[&Person]| sort::plain(&v.iter().map(|p| format!("{} {}", p.name, p.email)).collect::<Vec<_>>().join(" "));
        let files: Vec<&str> = mail.files.iter().map(|f| f.name.as_str()).collect();
        self.run("DELETE FROM words WHERE rowid = ?1", [id])?;
        self.run(
            "INSERT INTO words(rowid, sender, recipients, subject, body, files) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, list(&[&mail.from]), list(&mail.to.iter().chain(&mail.cc).collect::<Vec<_>>()), sort::plain(&mail.subject), sort::plain(&mail.text), sort::plain(&files.join(" "))],
        )
        .map(|_| ())
    }
    /// The full email has arrived: its text, its files and what search needs.
    pub fn fill(&self, id: i64, mail: &Mail) -> Res<()> {
        self.words(id, mail)?;
        self.run("DELETE FROM files WHERE message = ?1", [id])?;
        for f in mail.files.iter().filter(|f| !f.inline) {
            self.run("INSERT INTO files(message, part, name, mime, size, sort) VALUES (?1, ?2, ?3, ?4, ?5, ?6)", params![id, f.part as i64, f.name, f.mime, f.size as i64, sort::file_kind(&f.name, &f.mime) as i64])?;
        }
        self.run("UPDATE messages SET ready = 1, snippet = ?2, files = ?3 WHERE id = ?1", params![id, mail.snippet, mail.files.iter().any(|f| !f.inline)]).map(|_| ())
    }
    pub fn keep_raw(&self, id: i64, raw: &[u8]) -> Res<()> {
        let data = zstd::encode_all(raw, 3).map_err(oops)?;
        self.whole(|| {
            self.run("INSERT OR REPLACE INTO raw SELECT account, msgid, ?2 FROM messages WHERE id = ?1", params![id, data])?;
            let mail = Mail::read(raw);
            for twin in self.all("SELECT b.id FROM messages a JOIN messages b ON b.account = a.account AND b.msgid = a.msgid WHERE a.id = ?1", [id], |r| r.get(0))? {
                self.fill(twin, &mail)?;
            }
            Ok(())
        })
    }
    pub fn raw(&self, account: i64, msgid: &str) -> Res<Option<Vec<u8>>> {
        let z = self.one("SELECT data FROM raw WHERE account = ?1 AND msgid = ?2", params![account, msgid], |r| r.get::<_, Vec<u8>>(0))?;
        z.map(|z| zstd::decode_all(&z[..]).map_err(oops)).transpose()
    }
    pub fn raw_of(&self, id: i64) -> Res<Option<Vec<u8>>> {
        let Some((a, m)) = self.one("SELECT account, msgid FROM messages WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get::<_, String>(1)?)))? else { return Ok(None) };
        self.raw(a, &m)
    }
    /// The next emails whose text is still on the server only, newest first.
    pub fn missing(&self, account: i64, since: i64, limit: usize) -> Res<Vec<(i64, i64, Option<u32>, Option<String>, u64)>> {
        self.all(
            "SELECT id, sfolder, uid, remote, size FROM messages WHERE account = ?1 AND ready = 0 AND date >= ?2 AND size < 26214400 AND tries < 3 AND (uid IS NOT NULL OR remote IS NOT NULL) ORDER BY date DESC LIMIT ?3",
            params![account, since, limit as i64],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get::<_, i64>(4)? as u64)),
        )
    }

    // What the person does shows at once. `dirty` tells sync what to pass on.
    pub fn changes(&self, account: i64) -> Res<Vec<Change>> {
        self.all("SELECT id, dirty, folder, sfolder, uid, remote, seen, pinned FROM messages WHERE account = ?1 AND dirty <> 0", [account], |r| {
            Ok(Change { id: r.get(0)?, dirty: r.get(1)?, folder: r.get(2)?, sfolder: r.get(3)?, uid: r.get(4)?, remote: r.get(5)?, seen: r.get(6)?, pinned: r.get(7)? })
        })
    }
    /// The server took this change over, unless the person changed it again meanwhile.
    pub fn told(&self, c: &Change, bit: i64) -> Res<()> {
        match bit {
            FLAGS => self.run("UPDATE messages SET dirty = dirty & ~1 WHERE id = ?1 AND seen = ?2 AND pinned = ?3", params![c.id, c.seen, c.pinned])?,
            MOVE => self.run("UPDATE messages SET sfolder = ?2, uid = NULL, dirty = CASE WHEN folder = ?2 THEN dirty & ~2 ELSE dirty END WHERE id = ?1", params![c.id, c.folder])?,
            ERASE => self.run("DELETE FROM messages WHERE id = ?1", [c.id])?,
            _ => return Err("unknown".into()),
        };
        Ok(())
    }
    /// The same for labels: `sent` is what the server has now.
    pub fn told_labels(&self, id: i64, sent: &[i64]) -> Res<()> {
        if self.labels_of(id)? == sent {
            self.run("UPDATE messages SET dirty = dirty & ~8 WHERE id = ?1", [id])?;
        }
        Ok(())
    }
    /// The server says so. Our own unsent changes win.
    pub fn flags(&self, folder: i64, uid: u32, seen: bool, pinned: bool, labels: Option<&[i64]>) -> Res<bool> {
        let mut changed = self.run("UPDATE messages SET seen = ?3, pinned = ?4 WHERE sfolder = ?1 AND uid = ?2 AND dirty = 0 AND (seen <> ?3 OR pinned <> ?4)", params![folder, uid, seen, pinned])? > 0;
        if let Some(labels) = labels
            && let Some(id) = self.one("SELECT id FROM messages WHERE sfolder = ?1 AND uid = ?2 AND dirty = 0", params![folder, uid], |r| r.get::<_, i64>(0))?
        {
            changed |= self.set_labels(id, labels)?;
        }
        Ok(changed)
    }
    pub fn set_labels(&self, id: i64, labels: &[i64]) -> Res<bool> {
        let have = self.labels_of(id)?;
        let mut want = labels.to_vec();
        want.sort();
        if have == want {
            return Ok(false);
        }
        self.run("DELETE FROM labeled WHERE message = ?1", [id])?;
        for l in want {
            self.run("INSERT OR IGNORE INTO labeled VALUES (?1, ?2)", [id, l])?;
        }
        Ok(true)
    }
    pub fn labels_of(&self, id: i64) -> Res<Vec<i64>> {
        self.all("SELECT label FROM labeled WHERE message = ?1 ORDER BY label", [id], |r| r.get(0))
    }

    pub fn act(&self, threads: &[i64], act: &Act, now: i64) -> Res<()> {
        self.whole(|| {
            for &t in threads {
                self.act_one(t, None, act, now)?;
            }
            Ok(())
        })
    }
    /// On a whole conversation, or on one email of it.
    pub fn act_one(&self, t: i64, only: Option<i64>, act: &Act, now: i64) -> Res<()> {
        let m = only.map_or(String::new(), |id| format!(" AND id = {id}"));
        let account = self.number("SELECT account FROM messages WHERE thread = ?1", [t])?;
        let go = |to: i64, from: &str| {
            // An email that comes back to where the server still has it needs no move.
            self.run(&format!("UPDATE messages SET folder = ?2, snooze = 0, dirty = CASE WHEN sfolder = ?2 THEN dirty & ~2 ELSE dirty | 2 END WHERE thread = ?1 AND folder <> ?2{m} {from}"), [t, to]).map(|_| ())
        };
        let home = |r: Role| -> Res<i64> { self.folder_of(account, r)?.ok_or("no-folder".into()) };
        const INBOX: &str = "AND folder IN (SELECT id FROM folders WHERE role = 1)";
        // Sent mail stays in Sent, and Gmail's "All Mail" is not a place to move things out of.
        const LOOSE: &str = "AND folder IN (SELECT id FROM folders WHERE role NOT IN (2, 3, 7))";
        match act {
            Act::Read(on) => {
                self.run(&format!("UPDATE messages SET seen = ?2, dirty = dirty | 1 WHERE thread = ?1 AND seen <> ?2{m}"), params![t, on])?;
            }
            Act::Pin(true) => {
                let last = self.number("SELECT id FROM messages WHERE thread = ?1 ORDER BY date DESC LIMIT 1", [t])?;
                self.run("UPDATE messages SET pinned = 1, dirty = dirty | 1 WHERE id = ?1 AND pinned = 0", [last])?;
            }
            Act::Pin(false) => {
                self.run("UPDATE messages SET pinned = 0, dirty = dirty | 1 WHERE thread = ?1 AND pinned = 1", [t])?;
            }
            Act::Archive => {
                let to = match self.folder_of(account, Role::Archive)? {
                    Some(f) => f,
                    None => home(Role::All)?,
                };
                // From the inbox only, if something is there. The rest of the conversation may be filed elsewhere.
                let here = self.number(&format!("SELECT COUNT(*) FROM messages WHERE thread = ?1 {INBOX}"), [t])? > 0;
                go(to, if here { INBOX } else { LOOSE })?
            }
            Act::Trash => {
                let to = home(Role::Trash)?;
                // What is in the bin already goes for good.
                self.run(&format!("UPDATE messages SET dirty = dirty | 4 WHERE thread = ?1 AND folder = ?2{m}"), [t, to])?;
                self.run(&format!("UPDATE messages SET folder = ?2, snooze = 0, dirty = dirty | 2 WHERE thread = ?1 AND folder <> ?2{m} AND folder NOT IN (SELECT id FROM folders WHERE role = 7)"), [t, to])?;
            }
            Act::Junk => go(home(Role::Junk)?, LOOSE)?,
            Act::Inbox => go(home(Role::Inbox)?, LOOSE)?,
            Act::Move(f) => {
                if self.number("SELECT account FROM folders WHERE id = ?1", [f])? != account {
                    return Err("other-account".into());
                }
                go(*f, LOOSE)?
            }
            Act::Label(l, on) => {
                let sql = if *on { "INSERT OR IGNORE INTO labeled SELECT id, ?2 FROM messages WHERE thread = ?1" } else { "DELETE FROM labeled WHERE label = ?2 AND message IN (SELECT id FROM messages WHERE thread = ?1)" };
                self.run(sql, [t, *l])?;
                self.run("UPDATE messages SET dirty = dirty | 8 WHERE thread = ?1", [t])?;
            }
            Act::Snooze(until) => {
                self.run(&format!("UPDATE messages SET snooze = ?2 WHERE thread = ?1 {INBOX}"), [t, *until])?;
            }
            Act::Group(g) => {
                let who = self.one("SELECT addr FROM messages WHERE thread = ?1 AND mine = 0 ORDER BY date DESC LIMIT 1", [t], |r| r.get::<_, String>(0))?;
                if let Some(a) = who {
                    self.run("INSERT INTO people(addr, name, last, grp) VALUES (?1, '', 0, ?2) ON CONFLICT DO UPDATE SET grp = ?2", params![a.to_lowercase(), *g as i64])?;
                    self.run("UPDATE messages SET grp = ?2 WHERE addr = ?1 COLLATE NOCASE", params![a, *g as i64])?;
                }
            }
            Act::Follow(0) => {
                self.run("DELETE FROM follow WHERE thread = ?1", [t])?;
            }
            Act::Follow(days) => {
                let since = self.number("SELECT MAX(date) FROM messages WHERE thread = ?1 AND mine = 1", [t])?.max(1);
                self.run("INSERT OR REPLACE INTO follow(thread, since, last, due) VALUES (?1, ?2, (SELECT MAX(id) FROM messages), ?3)", [t, since, now + *days as i64 * DAY])?;
            }
        }
        Ok(())
    }

    /// The `WHERE` that fits a query, on `messages m`.
    fn filter(&self, q: &Query, now: i64) -> Res<(String, Vec<rusqlite::types::Value>)> {
        let mut w = vec!["m.dirty & 4 = 0".to_string()];
        let mut p: Vec<rusqlite::types::Value> = vec![];
        if let Some(a) = q.account {
            w.push(format!("m.account = {a}"));
        } else if let Some(id) = q.profile {
            let of: Vec<String> = self.accounts()?.iter().filter(|a| a.profile == id).map(|a| a.id.to_string()).collect();
            w.push(format!("m.account IN ({})", of.join(",")));
        }
        let role = |r: Role| format!("m.folder IN (SELECT id FROM folders WHERE role = {})", r as i64);
        let bin = "m.folder NOT IN (SELECT id FROM folders WHERE role IN (5, 6))";
        match &q.place {
            Place::Inbox => w.extend([role(Role::Inbox), format!("m.snooze <= {now}")]),
            Place::Snoozed => w.push(format!("m.snooze > {now}")),
            Place::Pinned => w.extend(["m.pinned = 1".into(), bin.into()]),
            Place::FollowUp => w.push(format!("m.mine = 1 AND {bin} AND m.thread IN (SELECT thread FROM follow)")),
            Place::Sent => w.push(format!("({} OR (m.mine = 1 AND {}))", role(Role::Sent), role(Role::All))),
            Place::Archive => w.push(format!("({} OR ({} AND NOT EXISTS (SELECT 1 FROM messages o WHERE o.thread = m.thread AND o.folder IN (SELECT id FROM folders WHERE role = 1))))", role(Role::Archive), role(Role::All))),
            Place::Junk => w.push(role(Role::Junk)),
            Place::Trash => w.push(role(Role::Trash)),
            Place::Folder(f) => {
                w.push(format!("m.folder = {f}"));
                if self.role(*f)? == Role::Inbox {
                    w.push(format!("m.snooze <= {now}"));
                }
            }
            Place::Label(l) => w.push(format!("m.id IN (SELECT message FROM labeled WHERE label = {l}) AND {bin}")),
            Place::Everywhere => w.push(bin.into()),
        }
        if q.unread {
            w.push("m.seen = 0".into());
        }
        if let Some(words) = sort::search(&q.text) {
            w.push("m.id IN (SELECT rowid FROM words WHERE words MATCH ?)".into());
            p.push(words.into());
        }
        Ok((w.join(" AND "), p))
    }
    pub fn list(&self, q: &Query, now: i64) -> Res<Vec<Row>> {
        let (w, p) = self.filter(q, now)?;
        // The group of a conversation is the one of its newest email from someone else.
        let group = q.group.map_or(String::new(), |g| format!("WHERE {} = {}", GROUP.replace("$", "x.thread"), g as i64));
        let sql = format!(
            "SELECT x.thread, x.d, x.s FROM (SELECT m.thread, MAX(m.date, m.snooze * (m.snooze <= {now})) d, MAX(m.snooze) s, MAX(MAX(m.date, m.snooze * (m.snooze <= {now}))) FROM messages m WHERE {w} GROUP BY m.thread) x {group} ORDER BY x.d DESC LIMIT {PAGE} OFFSET {}",
            q.skip
        );
        let sent = match q.place {
            Place::Folder(f) => matches!(self.role(f)?, Role::Sent | Role::Drafts),
            _ => q.place == Place::Sent,
        };
        let found = self.all(&sql, params_from_iter(p), |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?)))?;
        found.into_iter().map(|(t, date, snooze)| Ok(Row { date, snoozed: (snooze > now).then_some(snooze), ..self.row(t, sent)? })).collect()
    }
    pub fn row(&self, t: i64, sent: bool) -> Res<Row> {
        struct M(String, String, String, bool, bool, bool, bool, String, String, i64, i64, i64);
        let bin = "folder IN (SELECT id FROM folders WHERE role IN (5, 6))";
        let all = self.all(
            &format!("SELECT subject, snippet, CASE WHEN name = '' THEN addr ELSE name END, seen, pinned, files, mine, msgid, recipients, account, date, id FROM messages WHERE thread = ?1 AND ({bin}) = (SELECT MIN({bin}) FROM messages WHERE thread = ?1) ORDER BY date"),
            [t],
            |r| Ok(M(r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?, r.get(8)?, r.get(9)?, r.get(10)?, r.get(11)?)),
        )?;
        let (Some(first), Some(last)) = (all.first(), all.last()) else { return Ok(Row { id: t, ..Default::default() }) };
        let mut people: Vec<String> = vec![];
        // For a sent email the receiver matters, and in a conversation everybody else.
        let show = |list: &str| list.split('\n').filter_map(|p| p.rsplit_once(' ')).map(|(n, a)| if n.trim().is_empty() { a.to_string() } else { n.trim().to_string() }).collect::<Vec<_>>();
        for m in &all {
            if m.6 && (sent || all.iter().all(|m| m.6)) {
                people.extend(show(&m.8));
            } else if !m.6 {
                people.push(m.2.clone());
            }
        }
        let mut seen = vec![];
        people.retain(|p| !seen.contains(p) && { seen.push(p.clone()); true });
        let mut ids: Vec<&str> = all.iter().map(|m| m.7.as_str()).collect();
        ids.sort();
        ids.dedup();
        Ok(Row {
            id: t,
            account: last.9,
            // The picture of the one named first.
            face: if sent { None } else { all.iter().find(|m| !m.6).map(|m| m.11) },
            people: people.join(", "),
            subject: first.0.clone(),
            snippet: last.1.clone(),
            date: last.10,
            count: ids.len() as u32,
            unread: all.iter().any(|m| !m.3),
            pinned: all.iter().any(|m| m.4),
            files: all.iter().any(|m| m.5),
            labels: self.all("SELECT DISTINCT label FROM labeled WHERE message IN (SELECT id FROM messages WHERE thread = ?1)", [t], |r| r.get(0))?,
            waiting: self.one("SELECT since FROM follow WHERE thread = ?1", [t], |r| r.get(0))?,
            snoozed: None,
        })
    }
    pub fn group(&self, t: i64) -> Res<Group> {
        Ok(Group::EVERY[self.number(&format!("SELECT {}", GROUP.replace("$", "?1")), [t])?.clamp(0, 3) as usize])
    }
    pub fn counts(&self, q: &Query, now: i64) -> Res<Counts> {
        let mut c = Counts::default();
        let place = match q.place {
            Place::Folder(f) if self.role(f)? == Role::Inbox => Place::Folder(f),
            _ => Place::Inbox,
        };
        let (w, _) = self.filter(&Query { unread: true, text: "".into(), place, ..q.clone() }, now)?;
        let sql = format!("SELECT {}, COUNT(*) FROM (SELECT DISTINCT thread FROM messages m WHERE {w}) x GROUP BY 1", GROUP.replace("$", "x.thread"));
        for (g, n) in self.all(&sql, [], |r| Ok((r.get::<_, Option<i64>>(0)?, r.get::<_, u32>(1)?)))? {
            c.groups[g.unwrap_or(0).clamp(0, 3) as usize] += n;
        }
        c.follow = self.number("SELECT COUNT(*) FROM follow WHERE due <= ?1", [now])? as u32;
        c.snoozed = self.number("SELECT COUNT(DISTINCT thread) FROM messages WHERE snooze > ?1", [now])? as u32;
        c.drafts = self.number("SELECT COUNT(*) FROM things WHERE kind = 'draft'", [])? as u32;
        c.outbox = self.number("SELECT COUNT(*) FROM outbox", [])? as u32;
        Ok(c)
    }
    /// The emails of a conversation, oldest first, each once: id, account, msgid, seen, mine, ready.
    pub fn letters(&self, t: i64) -> Res<Vec<(i64, i64, bool, bool, bool)>> {
        let all = self.all("SELECT m.id, m.account, m.msgid, m.seen, m.mine, m.ready FROM messages m LEFT JOIN folders f ON f.id = m.folder WHERE m.thread = ?1 AND m.dirty & 4 = 0 ORDER BY m.date, f.role = 7, f.role = 1 DESC", [t], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
        })?;
        let mut had = std::collections::HashSet::new();
        Ok(all.into_iter().filter(|m| had.insert(m.2.clone())).map(|m| (m.0, m.1, m.3, m.4, m.5)).collect())
    }
    pub fn files_of(&self, id: i64) -> Res<Vec<FileInfo>> {
        self.all("SELECT id, name, mime, size FROM files WHERE message = ?1 ORDER BY part", [id], file)
    }
    pub fn attachments(&self, text: &str, sort: Sort, skip: usize) -> Res<Vec<Attachment>> {
        let mut w = String::from("m.folder NOT IN (SELECT id FROM folders WHERE role IN (5, 6))");
        if sort != Sort::Any {
            w += &format!(" AND f.sort = {}", sort as i64);
        }
        let words = sort::search(text);
        if words.is_some() {
            w += " AND m.id IN (SELECT rowid FROM words WHERE words MATCH ?)";
        }
        let sql = format!(
            "SELECT f.id, f.name, f.mime, f.size, m.thread, CASE WHEN m.name = '' THEN m.addr ELSE m.name END, m.subject, m.date FROM files f JOIN messages m ON m.id = f.message WHERE {w} GROUP BY m.account, m.msgid, f.part ORDER BY m.date DESC, f.part LIMIT {PAGE} OFFSET {skip}"
        );
        self.all(&sql, params_from_iter(words), |r| Ok(Attachment { file: file(r)?, thread: r.get(4)?, from: r.get(5)?, subject: r.get(6)?, date: r.get(7)? }))
    }
    /// The name and the content of a file.
    pub fn file(&self, id: i64) -> Res<(String, String, Vec<u8>)> {
        let (m, part, name, mime) = self.one("SELECT message, part, name, mime FROM files WHERE id = ?1", [id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)))?.ok_or("no-file")?;
        let raw = self.raw_of(m)?.ok_or("no-file")?;
        Ok((name, mime, crate::letter::part(&raw, part as usize).ok_or("no-file")?))
    }
    /// People to write to, the ones written to most first.
    pub fn people(&self, text: &str) -> Res<Vec<Person>> {
        let t = sort::plain(text.trim());
        if t.is_empty() {
            return Ok(vec![]);
        }
        let all = self.all("SELECT name, addr FROM people WHERE written + seen > 0 ORDER BY written * 5 + seen DESC, last DESC LIMIT 5000", [], |r| Ok(Person { name: r.get(0)?, email: r.get(1)? }))?;
        Ok(all.into_iter().filter(|p| sort::plain(&format!("{} {}", p.name, p.email)).split(' ').any(|w| w.starts_with(&t)) || sort::plain(&p.name).starts_with(&t)).take(6).collect())
    }
    /// Somebody the person writes to who has this name, but another address.
    pub fn namesake(&self, p: &Person) -> Res<Option<String>> {
        if p.name.trim().is_empty() || self.number("SELECT written FROM people WHERE addr = ?1", [p.email.to_lowercase()])? > 0 {
            return Ok(None);
        }
        self.one("SELECT addr FROM people WHERE name = ?1 AND addr <> ?2 AND written > 0", params![p.name, p.email.to_lowercase()], |r| r.get(0))
    }

    pub fn outbox(&self) -> Res<Vec<(Outgoing, i64)>> {
        let rows = self.all("SELECT id, json, at, error, state FROM outbox ORDER BY at", [], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?;
        rows.into_iter().map(|(id, j, at, error, state)| Ok((Outgoing { id, draft: serde_json::from_str(&j).map_err(oops)?, at, error }, state))).collect()
    }
}
const GROUP: &str = "IFNULL((SELECT grp FROM messages WHERE thread = $ AND mine = 0 ORDER BY date DESC LIMIT 1), 0)";
fn file(r: &Sql) -> rusqlite::Result<FileInfo> {
    Ok(FileInfo { id: r.get(0)?, name: r.get(1)?, mime: r.get(2)?, size: r.get::<_, i64>(3)? as u64 })
}
