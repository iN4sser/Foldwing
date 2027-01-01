//! Microsoft 365 and Outlook.com, through Microsoft Graph.
use crate::{
    Engine, Hub,
    letter::Mail,
    net::HTTP,
    store::{self, Box_, Res, Spot, oops},
};
use foldwing_shared::*;
use reqwest::{Method, RequestBuilder, Response};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Where Graph is. Only the tests change this.
fn base() -> String {
    #[cfg(debug_assertions)]
    if let Ok(b) = std::env::var("FOLDWING_TEST_GRAPH") {
        return b;
    }
    "https://graph.microsoft.com/v1.0".into()
}
pub struct Graph<'a> {
    e: &'a Engine,
    a: Account,
    me: String,
}
fn text(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or("").into()
}
impl<'a> Graph<'a> {
    pub fn new(e: &'a Engine, a: &Account) -> Graph<'a> {
        let me = if a.owner.is_some() { format!("{}/users/{}", base(), a.email) } else { format!("{}/me", base()) };
        Graph { e, a: a.clone(), me }
    }
    /// Sends a request, waits when Microsoft asks for patience, and renews the sign-in once.
    async fn send(&self, make: impl Fn() -> RequestBuilder) -> Res<Response> {
        for turn in 0..5 {
            let key = self.e.secret(&self.a).await?;
            // With this a moved email keeps its id.
            let r = make().bearer_auth(key).header("Prefer", "IdType=\"ImmutableId\"").send().await.map_err(|_| "offline")?;
            match r.status().as_u16() {
                200..300 => return Ok(r),
                401 if turn == 0 => self.e.forget_token(&self.a),
                401 => return Err("sign-in".into()),
                429 | 503 | 504 => {
                    let wait = r.headers().get("retry-after").and_then(|h| h.to_str().ok()?.parse().ok()).unwrap_or(5u64 << turn);
                    tokio::time::sleep(Duration::from_secs(wait.min(120))).await;
                }
                403 => return Err("no-access".into()),
                404 => return Err("gone".into()),
                410 => return Err("stale".into()),
                s => {
                    log::warn!("graph: {s}");
                    return Err("refused".into());
                }
            }
        }
        Err("offline".into())
    }
    async fn get(&self, url: &str) -> Res<Value> {
        self.send(|| HTTP.get(url)).await?.json().await.map_err(oops)
    }
    async fn tell(&self, method: Method, path: &str, body: Value) -> Res<Response> {
        let url = format!("{}{path}", self.me);
        self.send(|| {
            let r = HTTP.request(method.clone(), &url);
            if body.is_null() { r } else { r.json(&body) }
        })
        .await
    }
    /// The person's name and address.
    pub async fn who(&self) -> Res<(String, String)> {
        let v = self.get(&format!("{}?$select=displayName,mail,userPrincipalName", self.me)).await?;
        let mail = text(&v, "mail");
        Ok((text(&v, "displayName"), if mail.is_empty() { text(&v, "userPrincipalName") } else { mail }))
    }
    /// Fails if the person may not open this mailbox.
    pub async fn open(&self) -> Res<()> {
        self.get(&format!("{}/mailFolders/inbox?$select=id", self.me)).await.map(|_| ())
    }
    /// Sends an email. Returns its id at Microsoft and its Message-ID.
    pub async fn post(&self, mime: &[u8], slim: impl FnOnce() -> Res<Vec<u8>>) -> Res<(String, String)> {
        use base64::{Engine, engine::general_purpose::STANDARD};
        // Graph takes up to 4 MB at once. Larger files follow one by one.
        let big = mime.len() > 2_800_000;
        let body = STANDARD.encode(if big { slim()? } else { mime.to_vec() });
        let url = format!("{}/messages", self.me);
        let draft: Value = self.send(|| HTTP.post(&url).header("Content-Type", "text/plain").body(body.clone())).await?.json().await.map_err(oops)?;
        let id = text(&draft, "id");
        if big {
            for f in Mail::read(mime).files.iter().filter(|f| !f.inline) {
                let data = crate::letter::part(mime, f.part).ok_or("no-file")?;
                let s: Value = self.tell(Method::POST, &format!("/messages/{id}/attachments/createUploadSession"), json!({"AttachmentItem": {"attachmentType": "file", "name": f.name, "size": data.len(), "contentType": f.mime}})).await?.json().await.map_err(oops)?;
                let to = text(&s, "uploadUrl");
                let mut at = 0;
                // The pieces must be multiples of 320 KB.
                for piece in data.chunks(320 * 1024 * 9) {
                    let range = format!("bytes {at}-{}/{}", at + piece.len() - 1, data.len());
                    // This address carries its own permission, so our key stays here.
                    HTTP.put(&to).header("Content-Range", range).body(piece.to_vec()).send().await.and_then(|r| r.error_for_status()).map_err(|_| "offline")?;
                    at += piece.len();
                }
            }
        }
        self.tell(Method::POST, &format!("/messages/{id}/send"), Value::Null).await?;
        Ok((id, text(&draft, "internetMessageId").trim_matches(['<', '>']).into()))
    }
    /// The picture of the person, or of a colleague. None if there is none or this kind of account has none.
    pub async fn photo(&self, who: Option<&str>) -> Res<Option<Vec<u8>>> {
        let of = match who {
            Some(w) => format!("{}/users/{}", base(), url::form_urlencoded::byte_serialize(w.as_bytes()).collect::<String>()),
            None => self.me.clone(),
        };
        // The small one first. Personal accounts know only one size.
        for size in ["photos/96x96", "photo"] {
            match self.send(|| HTTP.get(format!("{of}/{size}/$value"))).await {
                Ok(r) => return r.bytes().await.map(|b| Some(b.to_vec())).map_err(|_| "offline".into()),
                Err(e) if e == "gone" || e == "refused" || e == "no-access" => {}
                Err(e) => return Err(e),
            }
        }
        Ok(None)
    }
    /// People of the same company.
    pub async fn colleagues(&self, part: &str) -> Res<Vec<Person>> {
        let part: String = part.chars().filter(|c| !matches!(c, '"' | '\\' | ':')).collect();
        let url = format!("{}/users", base());
        let search = format!("\"displayName:{part}\" OR \"mail:{part}\"");
        let v: Value = self.send(|| HTTP.get(&url).query(&[("$search", search.as_str()), ("$select", "displayName,mail"), ("$top", "6")]).header("ConsistencyLevel", "eventual")).await?.json().await.map_err(oops)?;
        Ok(v["value"].as_array().into_iter().flatten().map(|u| Person { name: text(u, "displayName"), email: text(u, "mail") }).filter(|p| !p.email.is_empty()).collect())
    }
    pub async fn away(&self) -> Res<Away> {
        let v = self.get(&format!("{}/mailboxSettings/automaticRepliesSetting", self.me)).await?;
        let plain = |k| crate::sort::text_of(&text(&v, k));
        Ok(Away { on: text(&v, "status") != "disabled", inside: plain("internalReplyMessage"), outside: plain("externalReplyMessage") })
    }
    pub async fn set_away(&self, w: &Away) -> Res<()> {
        let html = |t: &str| t.replace('&', "&amp;").replace('<', "&lt;").replace('\n', "<br>");
        let status = if w.on { "alwaysEnabled" } else { "disabled" };
        self.tell(Method::PATCH, "/mailboxSettings", json!({"automaticRepliesSetting": {"status": status, "externalAudience": "all", "internalReplyMessage": html(&w.inside), "externalReplyMessage": html(&w.outside)}})).await.map(|_| ())
    }

    async fn folders(&self) -> Res<bool> {
        let mut roles = vec![];
        for (name, role) in [("inbox", Role::Inbox), ("sentitems", Role::Sent), ("drafts", Role::Drafts), ("archive", Role::Archive), ("junkemail", Role::Junk), ("deleteditems", Role::Trash)] {
            match self.get(&format!("{}/mailFolders/{name}?$select=id", self.me)).await {
                Ok(v) => roles.push((text(&v, "id"), role)),
                Err(e) if e == "gone" => {}
                Err(e) => return Err(e),
            }
        }
        let mut list = vec![];
        let mut todo = vec![(format!("{}/mailFolders?$top=100&$select=id,displayName,childFolderCount", self.me), String::new())];
        while let Some((url, above)) = todo.pop() {
            let v = self.get(&url).await?;
            for f in v["value"].as_array().into_iter().flatten() {
                let (id, name) = (text(f, "id"), format!("{above}{}", text(f, "displayName")));
                if f["childFolderCount"].as_i64().unwrap_or(0) > 0 {
                    todo.push((format!("{}/mailFolders/{id}/childFolders?$top=100&$select=id,displayName,childFolderCount", self.me), format!("{name}{NEST}")));
                }
                let role = roles.iter().find(|r| r.0 == id).map_or(Role::Normal, |r| r.1);
                list.push((id, name, role));
            }
            if let Some(next) = v["@odata.nextLink"].as_str() {
                todo.push((next.into(), above));
            }
        }
        self.e.db().set_boxes(self.a.id, &list)
    }
    fn read(&self, v: &Value) -> Mail {
        let p = |v: &Value| Person { name: text(&v["emailAddress"], "name"), email: text(&v["emailAddress"], "address") };
        let l = |k: &str| v[k].as_array().into_iter().flatten().map(p).filter(|p| !p.email.is_empty()).collect::<Vec<_>>();
        // Its headers, if Graph gave them, know more than the other fields.
        let heads: String = v["internetMessageHeaders"].as_array().into_iter().flatten().map(|h| format!("{}: {}\r\n", text(h, "name"), text(h, "value"))).collect();
        let mut m = Mail::read(format!("{heads}\r\n").as_bytes());
        m.msgid = text(v, "internetMessageId").trim_matches(['<', '>']).into();
        if m.msgid.is_empty() {
            m.msgid = format!("{}@graph", text(v, "id"));
        }
        m.refs.push(format!("conversation:{}", text(v, "conversationId")));
        m.from = p(&v["from"]);
        (m.to, m.cc, m.reply) = (l("toRecipients"), l("ccRecipients"), l("replyTo"));
        m.subject = text(v, "subject");
        m.snippet = crate::sort::snippet(&text(v, "bodyPreview"));
        m.text = m.snippet.clone();
        m.date = time(&text(v, "receivedDateTime"));
        m.group = crate::sort::group(&m, m.unsubscribe.is_some(), heads.to_lowercase().contains("auto-submitted: auto"));
        m
    }
    /// Microsoft remembers what we have seen and tells only what is new.
    async fn sync(&self, b: &Box_) -> Res<(bool, Vec<i64>)> {
        let first = format!("{}/mailFolders/{}/messages/delta?$select=internetMessageId,conversationId,subject,from,toRecipients,ccRecipients,replyTo,receivedDateTime,isRead,flag,categories,bodyPreview,internetMessageHeaders", self.me, b.path);
        let mut url = if b.delta.is_empty() { first.clone() } else { b.delta.clone() };
        let (mut changed, mut news) = (false, vec![]);
        loop {
            let v = match self.get(&url).await {
                // Its memory ran out, so we look at everything again.
                Err(e) if e == "stale" && url != first => {
                    url = first.clone();
                    continue;
                }
                r => r?,
            };
            {
                let db = self.e.db();
                db.whole(|| {
                    for m in v["value"].as_array().into_iter().flatten() {
                        let id = text(m, "id");
                        changed = true;
                        if !m["@removed"].is_null() {
                            // Moved emails are removed here and appear elsewhere under the same id.
                            db.run("DELETE FROM messages WHERE account = ?1 AND remote = ?2 AND sfolder = ?3 AND dirty = 0", rusqlite::params![self.a.id, id, b.id])?;
                            continue;
                        }
                        let have = db.one("SELECT id, seen, pinned, dirty FROM messages WHERE account = ?1 AND remote = ?2", rusqlite::params![self.a.id, id], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, bool>(1)?, r.get::<_, bool>(2)?, r.get::<_, i64>(3)?)))?;
                        let pinned = m["flag"]["flagStatus"].as_str().map(|f| f == "flagged");
                        let row = match have {
                            Some((row, seen, pin, 0)) => {
                                db.run("UPDATE messages SET folder = ?2, sfolder = ?2, seen = ?3, pinned = ?4 WHERE id = ?1", rusqlite::params![row, b.id, m["isRead"].as_bool().unwrap_or(seen), pinned.unwrap_or(pin)])?;
                                Some(row)
                            }
                            Some(_) => None,
                            None => {
                                let row = db.add(&self.a, b.id, &Spot::Remote(id), m["isRead"].as_bool().unwrap_or(true), pinned.unwrap_or(false), 0, &self.read(m))?;
                                news.extend(row);
                                row
                            }
                        };
                        if let (Some(row), Some(c)) = (row, m["categories"].as_array()) {
                            let l = c.iter().filter_map(|c| c.as_str()).map(|c| db.label(c)).collect::<Res<Vec<_>>>()?;
                            db.set_labels(row, &l)?;
                        }
                    }
                    Ok(())
                })?;
                if let Some(d) = v["@odata.deltaLink"].as_str() {
                    db.run("UPDATE folders SET delta = ?2, synced = 1 WHERE id = ?1", rusqlite::params![b.id, d])?;
                    return Ok((changed, if b.synced { news } else { vec![] }));
                }
            }
            self.e.emit(Event::Changed);
            url = text(&v, "@odata.nextLink");
            if url.is_empty() {
                return Err("refused".into());
            }
        }
    }
    async fn push(&self) -> Res<HashSet<i64>> {
        let mut touched = HashSet::new();
        let all = self.e.db().changes(self.a.id)?;
        for c in all {
            let Some(id) = c.remote.clone() else { continue };
            touched.extend([c.folder, c.sfolder]);
            let mut done = vec![];
            let r: Res<()> = async {
                if c.dirty & store::ERASE != 0 {
                    self.tell(Method::DELETE, &format!("/messages/{id}"), Value::Null).await?;
                    done.push(store::ERASE);
                    return Ok(());
                }
                if c.dirty & (store::FLAGS | store::LABELS) != 0 {
                    let (have, names) = {
                        let db = self.e.db();
                        let have = db.labels_of(c.id)?;
                        let names: Vec<String> = db.labels()?.into_iter().filter(|l| have.contains(&l.id)).map(|l| l.name).collect();
                        (have, names)
                    };
                    let mut body = json!({"isRead": c.seen, "flag": {"flagStatus": if c.pinned { "flagged" } else { "notFlagged" }}});
                    if c.dirty & store::LABELS != 0 {
                        body["categories"] = json!(names);
                    }
                    self.tell(Method::PATCH, &format!("/messages/{id}"), body).await?;
                    done.push(store::FLAGS);
                    if c.dirty & store::LABELS != 0 {
                        self.e.db().told_labels(c.id, &have)?;
                    }
                }
                if c.dirty & store::MOVE != 0 {
                    let to = self.e.db().one("SELECT path FROM folders WHERE id = ?1", [c.folder], |r| r.get::<_, String>(0))?;
                    if let Some(to) = to {
                        self.tell(Method::POST, &format!("/messages/{id}/move"), json!({"destinationId": to})).await?;
                    }
                    done.push(store::MOVE);
                }
                Ok(())
            }
            .await;
            let db = self.e.db();
            match r {
                Err(e) if e == "gone" => drop(db.run("DELETE FROM messages WHERE id = ?1", [c.id])?),
                Err(e) => return Err(e),
                Ok(()) => {
                    for d in done {
                        db.told(&c, d)?;
                    }
                }
            }
        }
        Ok(touched)
    }
    async fn text(&self, id: i64) -> Res<()> {
        let Some(remote) = self.e.db().one("SELECT remote FROM messages WHERE id = ?1", [id], |r| r.get::<_, Option<String>>(0))?.flatten() else { return Ok(()) };
        let r = async { self.send(|| HTTP.get(format!("{}/messages/{remote}/$value", self.me))).await?.bytes().await.map_err(|_| "offline".to_string()) }.await;
        let db = self.e.db();
        match r {
            Ok(raw) => db.keep_raw(id, &raw),
            Err(e) if matches!(e.as_str(), "gone" | "refused" | "no-access") => db.run("UPDATE messages SET tries = tries + 1 WHERE id = ?1", [id]).map(|_| ()),
            Err(e) => Err(e),
        }
    }
    async fn serve(&self, hub: &Hub) -> Res<()> {
        for id in hub.wishes() {
            self.text(id).await?;
            self.e.emit(Event::Changed);
        }
        Ok(())
    }
}
/// How often to look for new emails.
const LOOK: Duration = Duration::from_secs(45);
/// 2027-01-01T12:00:00Z in seconds.
fn time(s: &str) -> i64 {
    mail_parser::DateTime::parse_rfc3339(s).map_or(0, |d| d.to_timestamp())
}
pub async fn keep(e: &Arc<Engine>, id: i64, hub: &Hub) -> Res<()> {
    let a = e.db().account(id)?;
    let g = Graph::new(e, &a);
    // The list of folders is shown before the first emails are here.
    if g.folders().await? {
        e.emit(Event::Changed);
    }
    let (mut everything, mut first) = (Instant::now(), true);
    loop {
        hub.busy(e, true);
        g.serve(hub).await?;
        let mut touched = g.push().await?;
        touched.extend(hub.looks());
        let full = hub.everything() || Instant::now() >= everything;
        let mut changed = !touched.is_empty();
        if full && !first {
            changed |= g.folders().await?;
        }
        first = false;
        let boxes = e.db().boxes(id)?;
        for b in boxes {
            if full || b.role == Role::Inbox || touched.contains(&b.id) {
                let (c, news) = g.sync(&b).await?;
                changed |= c;
                if b.role == Role::Inbox && !news.is_empty() {
                    let mut r = Ok(());
                    for n in news.iter().take(20) {
                        r = r.and(g.text(*n).await);
                    }
                    // They are known now and never new again, so this comes before any trouble.
                    e.arrived(&a, &news)?;
                    r?;
                }
                g.serve(hub).await?;
            }
        }
        changed |= e.answered()?;
        if full {
            everything = Instant::now() + Duration::from_secs(300);
        }
        if changed {
            e.emit(Event::Changed);
        }
        let since = e.since();
        // New emails are not kept waiting while thousands of older ones are fetched.
        let pause = everything.min(Instant::now() + LOOK);
        loop {
            let next = e.db().missing(id, since, 8)?;
            if next.is_empty() {
                break;
            }
            // Microsoft allows four at the same time for one mailbox.
            for four in next.chunks(4) {
                futures::future::try_join_all(four.iter().map(|n| g.text(n.0))).await?;
            }
            g.serve(hub).await?;
            hub.left(e, id, since);
            if hub.called() || Instant::now() >= pause {
                break;
            }
        }
        if !hub.called() && Instant::now() < pause {
            hub.busy(e, false);
            tokio::select! { _ = hub.wake.notified() => {}, _ = tokio::time::sleep(LOOK) => {} }
        }
        hub.answered();
    }
}
