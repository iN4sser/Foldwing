//! Sending: the outbox, SMTP, and what happens around a sent email.
use crate::{
    Engine, graph::Graph, imap,
    letter::{self, Mail},
    net, now,
    sort::re,
    store::{Res, Spot, oops},
};
use foldwing_shared::*;
use lettre::{
    AsyncSmtpTransport, AsyncTransport, Tokio1Executor,
    address::Envelope,
    transport::smtp::{
        authentication::{Credentials, Mechanism},
        client::{Tls, TlsParameters},
    },
};
use rusqlite::params;
use std::sync::Arc;
use std::time::Duration;

pub fn lost(e: lettre::transport::smtp::Error) -> String {
    log::warn!("smtp: {e}");
    let code = e.status().map(|c| c.to_string()).unwrap_or_default();
    match code.as_str() {
        "535" | "534" | "530" | "538" => "smtp-password",
        "550" | "551" | "553" | "554" => "refused-receiver",
        "552" => "too-big",
        "" if e.is_client() => "smtp-password",
        "" => "smtp-offline",
        _ => "refused",
    }
    .into()
}
pub fn smtp(a: &Account, secret: &str) -> Res<AsyncSmtpTransport<Tokio1Executor>> {
    net::allowed(&a.smtp)?;
    let host = a.smtp.host.clone();
    let tls = TlsParameters::new(host.clone()).map_err(oops)?;
    let b = AsyncSmtpTransport::<Tokio1Executor>::builder_dangerous(host).port(a.smtp.port).timeout(Some(Duration::from_secs(60)));
    let b = match a.smtp.security {
        Security::Tls => b.tls(Tls::Wrapper(tls)),
        Security::StartTls => b.tls(Tls::Required(tls)),
        Security::Plain => b,
    };
    let how = if a.kind == Kind::Google { vec![Mechanism::Xoauth2] } else { vec![Mechanism::Plain, Mechanism::Login] };
    Ok(b.credentials(Credentials::new(a.user.clone(), secret.into())).authentication(how)
        // The real name of this computer is nobody's business.
        .hello_name(lettre::transport::smtp::extension::ClientId::Domain("localhost".into()))
        .build())
}
pub fn valid(email: &str) -> bool {
    re!(r"^[^\s@<>,;]+@[^\s@<>,;]+\.[^\s@<>,;.]+$").is_match(email) && email.parse::<lettre::Address>().is_ok()
}

impl Engine {
    /// Puts an email into the outbox, complete with its files, so that it can leave even if they are gone later.
    pub(crate) fn queue(&self, mut d: Draft, at: i64) -> Res<i64> {
        let db = self.db();
        let a = db.account(d.account)?;
        for p in d.to.iter_mut().chain(&mut d.cc).chain(&mut d.bcc) {
            p.email = p.email.trim().into();
            if !valid(&p.email) {
                return Err("bad-address".into());
            }
        }
        if d.to.is_empty() && d.cc.is_empty() && d.bcc.is_empty() {
            return Err("no-receiver".into());
        }
        let mut files = vec![];
        for f in &d.files {
            files.push(match f.file {
                Some(id) => db.file(id)?,
                None => {
                    let data = std::fs::read(&f.path).map_err(|_| "no-file")?;
                    (f.name.clone(), mime(&f.name).to_string(), data)
                }
            });
        }
        let size: usize = files.iter().map(|f| f.2.len()).sum();
        if size > 25 << 20 {
            return Err("too-big".into());
        }
        let parent = match d.answers {
            Some(id) => db.raw_of(id)?.map(|r| Mail::read(&r)),
            None => None,
        };
        let msgid = letter::new_id(&a.email);
        let at = if at == 0 { now() + db.settings().undo as i64 } else { at };
        let raw = letter::build(&a, &d, &msgid, at, parent.as_ref().map(|p| (p.msgid.as_str(), &p.refs[..])), files, a.kind == Kind::Microsoft)?;
        let old = std::mem::take(&mut d.id);
        db.whole(|| {
            db.run("INSERT INTO outbox(json, at, raw, msgid) VALUES (?1, ?2, ?3, ?4)", params![serde_json::to_string(&d).map_err(oops)?, at, raw, msgid])?;
            let id = db.0.last_insert_rowid();
            db.drop_thing("draft", old)?;
            Ok(id)
        })
    }
    /// Sends what is due.
    pub(crate) fn post(self: &Arc<Self>) -> Res<()> {
        let due: Vec<i64> = self.db().all("SELECT id FROM outbox WHERE state = 0 AND error = '' AND at <= ?1", [now()], |r| r.get(0))?;
        for id in due {
            self.db().run("UPDATE outbox SET state = 1 WHERE id = ?1", [id])?;
            let e = self.clone();
            tokio::spawn(async move {
                let r = e.deliver(id).await;
                match r {
                    Ok(()) => e.emit(Event::Sent(id)),
                    Err(code) => {
                        // Without a connection the email simply waits.
                        let wait = matches!(code.as_str(), "offline" | "smtp-offline");
                        let _ = if wait { e.db().run("UPDATE outbox SET state = 0, at = ?2 WHERE id = ?1", [id, now() + 60]) } else { e.db().run("UPDATE outbox SET state = 0, error = ?2 WHERE id = ?1", params![id, code]) };
                        if !wait {
                            e.emit(Event::NotSent(id, code));
                        }
                    }
                }
                e.emit(Event::Changed);
            });
        }
        Ok(())
    }
    async fn deliver(self: &Arc<Self>, id: i64) -> Res<()> {
        let (json, raw, msgid) = self.db().one("SELECT json, raw, msgid FROM outbox WHERE id = ?1", [id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Vec<u8>>(1)?, r.get::<_, String>(2)?)))?.ok_or("gone")?;
        let d: Draft = serde_json::from_str(&json).map_err(oops)?;
        let a = self.db().account(d.account)?;
        let mut mail = Mail::read(&raw);
        let sent = self.db().folder_of(a.id, Role::Sent)?;
        let mut row = None;
        if a.kind == Kind::Microsoft {
            let (remote, known_as) = Graph::new(self, &a).post(&raw, || self.slim(&a, &d, &msgid, &mail)).await?;
            mail.msgid = known_as;
            if let Some(f) = sent {
                row = self.db().add(&a, f, &Spot::Remote(remote), true, false, raw.len() as u64, &mail)?;
            }
        } else {
            let secret = self.secret(&a).await?;
            let all = d.to.iter().chain(&d.cc).chain(&d.bcc).map(|p| p.email.parse().map_err(|_| "bad-address")).collect::<Result<Vec<_>, _>>()?;
            let envelope = Envelope::new(Some(a.email.parse().map_err(|_| "bad-address")?), all).map_err(oops)?;
            smtp(&a, &secret)?.send_raw(&envelope, &raw).await.map_err(lost)?;
            // Gmail keeps a copy by itself.
            if a.kind == Kind::Password
                && let Err(e) = imap::file_away(self, &a, &raw).await
            {
                log::warn!("no copy in Sent: {e}");
            }
            if let Some(f) = sent {
                row = self.db().add_moving(&a, f, raw.len() as u64, &mail)?;
            }
        }
        {
            let db = self.db();
            db.run("DELETE FROM outbox WHERE id = ?1", [id])?;
            if let Some(row) = row {
                db.keep_raw(row, &raw)?;
                let t = db.number("SELECT thread FROM messages WHERE id = ?1", [row])?;
                // Whoever answers no longer waits for an answer, until the next reminder.
                db.act_one(t, None, &Act::Follow(0), now())?;
                if d.follow > 0 {
                    db.act_one(t, None, &Act::Follow(d.follow), now())?;
                }
            }
        }
        if let (Some(h), Some(f)) = (self.hub(a.id), sent) {
            h.look(f);
        }
        Ok(())
    }
    /// The same email without its files, for servers that take large files separately.
    fn slim(&self, a: &Account, d: &Draft, msgid: &str, full: &Mail) -> Res<Vec<u8>> {
        let parent = full.refs.last().map(|p| (p.as_str(), &full.refs[..]));
        letter::build(a, d, msgid, full.date, parent, vec![], true)
    }
}
pub fn mime(name: &str) -> &'static str {
    match name.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "txt" | "md" | "log" => "text/plain",
        "csv" => "text/csv",
        "zip" => "application/zip",
        "doc" => "application/msword",
        "xls" => "application/vnd.ms-excel",
        "ppt" => "application/vnd.ms-powerpoint",
        "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet",
        "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        "mp4" => "video/mp4",
        "mp3" => "audio/mpeg",
        "ics" => "text/calendar",
        _ => "application/octet-stream",
    }
}
