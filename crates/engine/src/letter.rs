//! Reading and writing emails.
use crate::sort;
use foldwing_shared::*;
use mail_builder::{MessageBuilder, headers::address::Address as To, mime::MimePart};
use mail_parser::{Address, HeaderValue, Message, MessageParser, MimeHeaders, PartType};

#[derive(Clone, Debug, Default)]
pub struct MailFile {
    pub part: usize,
    pub name: String,
    pub mime: String,
    pub size: u64,
    /// Shown inside the text, such as a logo.
    pub inline: bool,
    pub cid: String,
}
#[derive(Clone, Debug, Default)]
pub struct Mail {
    pub msgid: String,
    pub refs: Vec<String>,
    pub from: Person,
    pub reply: Vec<Person>,
    pub to: Vec<Person>,
    pub cc: Vec<Person>,
    pub date: i64,
    pub subject: String,
    pub snippet: String,
    pub text: String,
    pub html: Option<String>,
    pub files: Vec<MailFile>,
    pub group: Group,
    /// List-Unsubscribe, and whether one click is enough.
    pub unsubscribe: Option<(String, bool)>,
    /// The receiving server says that the sender is not who it claims to be.
    pub forged: bool,
}

fn people(a: Option<&Address>) -> Vec<Person> {
    a.map(|a| {
        a.iter()
            .filter_map(|p| Some(Person { name: p.name().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" "), email: p.address()?.trim().to_string() }))
            .filter(|p| !p.email.is_empty())
            .collect()
    })
    .unwrap_or_default()
}
fn ids(h: &HeaderValue) -> Vec<String> {
    match h {
        HeaderValue::Text(t) => vec![t.to_string()],
        HeaderValue::TextList(l) => l.iter().map(|t| t.to_string()).collect(),
        _ => vec![],
    }
}
fn header(m: &Message, name: &str) -> Option<String> {
    m.header_raw(name).map(|h| h.split_whitespace().collect::<Vec<_>>().join(" "))
}
impl Mail {
    /// Reads a full email, or only its headers.
    pub fn read(raw: &[u8]) -> Mail {
        let Some(m) = MessageParser::default().parse(raw) else { return Mail::default() };
        let mut refs = ids(m.references());
        refs.extend(ids(m.in_reply_to()));
        refs.dedup();
        let html = m.html_part(0).filter(|p| p.is_text_html()).and_then(|p| p.text_contents()).map(String::from);
        let text = match &html {
            // The plain version is often poor or says "use another program".
            Some(h) => sort::text_of(h),
            None => m.body_text(0).unwrap_or_default().to_string(),
        };
        let used = html.as_deref().unwrap_or("");
        let files = m
            .parts
            .iter()
            .enumerate()
            .filter(|(i, p)| *i > 0 && !p.is_multipart() && (m.attachments.contains(&(*i as u32)) || p.content_id().is_some_and(|_| p.is_binary())))
            .map(|(part, p)| {
                let cid = p.content_id().unwrap_or("").trim_matches(['<', '>']).to_string();
                let mime = p.content_type().map_or("application/octet-stream".into(), |c| format!("{}/{}", c.ctype(), c.subtype().unwrap_or("octet-stream")).to_lowercase());
                let inline = !cid.is_empty() && used.contains(&format!("cid:{cid}"));
                let name = p.attachment_name().map(String::from).unwrap_or_else(|| match &p.body {
                    PartType::Message(m) => format!("{}.eml", m.subject().unwrap_or("email")),
                    _ if mime == "text/calendar" => "invite.ics".into(),
                    _ => format!("file-{part}"),
                });
                MailFile { part, name: sort::file_name(&name), mime, size: p.len() as u64, inline, cid }
            })
            .collect();
        let mut mail = Mail {
            refs,
            from: people(m.from()).into_iter().next().unwrap_or_default(),
            reply: people(m.reply_to()),
            to: people(m.to()),
            cc: people(m.cc()),
            date: m.date().map_or(0, |d| d.to_timestamp()),
            subject: m.subject().unwrap_or("").split_whitespace().collect::<Vec<_>>().join(" "),
            snippet: sort::snippet(&text),
            text,
            html,
            files,
            unsubscribe: header(&m, "List-Unsubscribe").map(|u| (u, header(&m, "List-Unsubscribe-Post").is_some())),
            // Only the first one comes from the person's own server. Anyone can write more of them.
            forged: header(&m, "Authentication-Results").is_some_and(|a| a.to_lowercase().contains("dmarc=fail")),
            ..Default::default()
        };
        mail.msgid = m.message_id().map(String::from).unwrap_or_else(|| {
            use sha2::Digest;
            let h = sha2::Sha256::digest(format!("{}|{}|{}|{}", mail.date, mail.from.email, mail.subject, mail.to.first().map_or("", |p| &p.email)));
            format!("{}@none.foldwing", h[..12].iter().map(|b| format!("{b:02x}")).collect::<String>())
        });
        let bulk = mail.unsubscribe.is_some() || m.header_raw("List-Id").is_some() || header(&m, "Precedence").is_some_and(|p| matches!(p.to_lowercase().as_str(), "bulk" | "list" | "junk"));
        let machine = header(&m, "Auto-Submitted").is_some_and(|a| !a.eq_ignore_ascii_case("no")) || m.header_raw("Feedback-ID").is_some();
        mail.group = sort::group(&mail, bulk, machine);
        mail
    }
}
/// The content of one part of an email.
pub fn part(raw: &[u8], i: usize) -> Option<Vec<u8>> {
    let m = MessageParser::default().parse(raw)?;
    let p = m.parts.get(i)?;
    Some(match &p.body {
        PartType::Message(m) => m.raw_message().to_vec(),
        _ => p.contents().to_vec(),
    })
}
pub fn inline(raw: &[u8], cid: &str) -> Option<(String, Vec<u8>)> {
    let f = Mail::read(raw).files.into_iter().find(|f| f.cid == cid)?;
    Some((f.mime, part(raw, f.part)?))
}

pub fn new_id(email: &str) -> String {
    let mut b = [0u8; 16];
    getrandom::fill(&mut b).expect("the system has random numbers");
    // Only the domain: nothing about this computer.
    format!("{}@{}", b.iter().map(|b| format!("{b:02x}")).collect::<String>(), email.rsplit('@').next().unwrap_or("foldwing"))
}
/// An email ready to send. `files` are name, type and content. Blind copies are only named where the server takes them out.
pub fn build(a: &Account, d: &Draft, msgid: &str, date: i64, answers: Option<(&str, &[String])>, files: Vec<(String, String, Vec<u8>)>, name_bcc: bool) -> Result<Vec<u8>, String> {
    let list = |v: &[Person]| To::new_list(v.iter().map(|p| To::new_address((!p.name.is_empty()).then(|| p.name.clone()), p.email.clone())).collect());
    let mut m = MessageBuilder::new().from((a.name.clone(), a.email.clone())).message_id(msgid.to_string()).date(date).subject(d.subject.clone()).header("User-Agent", mail_builder::headers::raw::Raw::new("Foldwing"));
    if !d.to.is_empty() {
        m = m.to(list(&d.to));
    }
    if !d.cc.is_empty() {
        m = m.cc(list(&d.cc));
    }
    if name_bcc && !d.bcc.is_empty() {
        m = m.bcc(list(&d.bcc));
    }
    if let Some((id, refs)) = answers {
        let mut all = refs.to_vec();
        all.retain(|r| r != id);
        all.push(id.into());
        m = m.in_reply_to(id.to_string()).references(all);
    }
    let (html, pictures) = take_pictures(&crate::clean::outgoing(&d.html));
    let page = format!("<!doctype html><html><head><meta charset=\"utf-8\"></head><body>{html}</body></html>");
    let mut body = MimePart::new("text/html", page);
    if !pictures.is_empty() {
        let mut parts = vec![body];
        parts.extend(pictures.into_iter().enumerate().map(|(i, (mime, data))| MimePart::new(mime, data).inline().cid(format!("picture{i}@foldwing"))));
        body = MimePart::new("multipart/related", parts);
    }
    body = MimePart::new("multipart/alternative", vec![MimePart::new("text/plain", sort::text_of(&html)), body]);
    if !files.is_empty() {
        let mut parts = vec![body];
        parts.extend(files.into_iter().map(|(name, mime, data)| MimePart::new(mime, data).attachment(name)));
        body = MimePart::new("multipart/mixed", parts);
    }
    m.body(body).write_to_vec().map_err(crate::store::oops)
}
/// Pictures pasted into the text become parts of the email, because many programs do not show them otherwise.
fn take_pictures(html: &str) -> (String, Vec<(String, Vec<u8>)>) {
    use base64::Engine;
    static PICTURE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new(r#"src="data:(image/(?:png|jpeg|gif|webp));base64,([A-Za-z0-9+/=\s]+)""#).unwrap());
    let mut all = vec![];
    let html = PICTURE.replace_all(html, |c: &regex::Captures| match base64::engine::general_purpose::STANDARD.decode(c[2].split_whitespace().collect::<String>()) {
        Ok(b) => {
            all.push((c[1].to_string(), b));
            format!("src=\"cid:picture{}@foldwing\"", all.len() - 1)
        }
        Err(_) => String::new(),
    });
    (html.into_owned(), all)
}
