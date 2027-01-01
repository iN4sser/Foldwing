//! Makes the HTML of an email safe to show: no scripts, no forms, no trackers, and no picture that reports back.
use crate::sort::{self, re};
use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD as B64};
use regex::Captures;
use std::collections::HashSet;
use std::sync::LazyLock;

pub struct Clean {
    pub html: String,
    pub css: String,
    pub paper: bool,
    pub trackers: u32,
    pub hidden: u32,
}
const STYLES: &[&str] = &[
    "color", "background", "background-color", "font", "font-family", "font-size", "font-style", "font-weight", "font-variant", "line-height", "letter-spacing", "text-align", "text-decoration", "text-transform", "text-indent",
    "vertical-align", "white-space", "word-break", "word-wrap", "overflow-wrap", "direction", "unicode-bidi", "width", "max-width", "min-width", "height", "max-height", "min-height", "padding", "padding-left", "padding-right",
    "padding-top", "padding-bottom", "padding-inline-start", "padding-inline-end", "margin", "margin-left", "margin-right", "margin-top", "margin-bottom", "margin-inline-start", "margin-inline-end", "border", "border-left",
    "border-right", "border-top", "border-bottom", "border-color", "border-width", "border-style", "border-radius", "border-collapse", "border-spacing", "display", "float", "clear", "table-layout", "list-style", "list-style-type",
    "box-sizing", "opacity", "object-fit",
];
static SAFE: LazyLock<ammonia::Builder<'static>> = LazyLock::new(|| {
    let mut b = ammonia::Builder::default();
    b.add_tags(["font", "center", "u", "big", "section", "article", "main", "header", "footer"])
        .add_generic_attributes(["style", "class", "dir", "align", "valign", "bgcolor", "width", "height", "title", "lang"])
        .add_tag_attributes("table", ["border", "cellpadding", "cellspacing"])
        .add_tag_attributes("font", ["color", "face", "size"])
        .add_tag_attributes("td", ["nowrap", "background"])
        .filter_style_properties(STYLES.iter().copied().collect())
        .url_schemes(HashSet::from(["http", "https", "mailto", "tel", "cid", "data"]))
        .url_relative(ammonia::UrlRelative::Deny)
        .link_rel(None);
    b
});
fn image_tag() -> &'static regex::Regex {
    re!(r#"<img(?:\s+[^\s=>"]+(?:="[^"]*")?)*\s*/?>"#)
}
fn attribute(tag: &str, name: &str) -> Option<String> {
    let i = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(tag[i..].split('"').next()?.replace("&amp;", "&"))
}
/// Addresses whose only purpose is to tell the sender that, when and where an email was opened.
fn reports(url: &str) -> bool {
    re!(r"(?i)/wf/open|/track(ing)?/open|/open\.(php|aspx|gif)|/o\.gif|/pixel[./?]|[./]pixel\.|/beacon|mailtrack\.io|/e/o/|/trk\?|list-manage\.com/track|/ss/o/|/openrate|getnotify\.com|yesware\.com|bananatag\.com|mailfoogae|sidekickopen|cirrusinsight|emltrk\.com|/mo/|google-analytics\.com|doubleclick\.net|/imp\?|/1x1|spacer\.gif\?|/open/log").is_match(url)
}
fn tiny(tag: &str) -> bool {
    let small = |n: &str| attribute(tag, n).is_some_and(|v| matches!(v.trim_end_matches("px").trim(), "0" | "1" | "2"));
    let style = attribute(tag, "style").unwrap_or_default().replace(' ', "").to_lowercase();
    (small("width") && small("height")) || style.contains("display:none") || re!(r"(^|;)(max-)?(width|height):[012]px").is_match(&style) || re!(r"(^|;)opacity:0(;|$)").is_match(&style)
}
/// `base` is where the interface finds pictures. They come through the engine, which sends no cookies.
pub fn incoming(html: &str, letter: i64, images: bool, base: &str) -> Clean {
    let (mut trackers, mut hidden) = (0, 0);
    let css: String = re!(r"(?is)<style\b[^>]*>(.*?)</style\s*>").captures_iter(html).map(|c| style(&c[1])).collect::<Vec<_>>().join("\n");
    let body = SAFE.clean(html).to_string();
    let body = image_tag().replace_all(&body, |c: &Captures| {
        let tag = &c[0];
        let src = attribute(tag, "src").unwrap_or_default();
        let low = src.to_lowercase();
        let to = if let Some(cid) = src.strip_prefix("cid:") {
            format!("{base}cid/{letter}/{}", B64.encode(cid))
        } else if low.starts_with("data:image/") && !low.starts_with("data:image/svg") {
            return tag.to_string();
        } else if low.starts_with("http") {
            if tiny(tag) || reports(&src) {
                trackers += 1;
                return String::new();
            }
            if !images {
                hidden += 1;
                return tag.replace(" src=\"", " data-hidden=\"");
            }
            format!("{base}web/{}", B64.encode(&src))
        } else {
            return String::new();
        };
        re!(r#" src="[^"]*""#).replace(tag, regex::NoExpand(&format!(" src=\"{to}\""))).into_owned()
    });
    let body = re!(r#"(?i)\bbackground="[^"]*""#).replace_all(&body, "");
    let body = re!(r#"(?is)<a\b([^>]*)>(.*?)</a>"#).replace_all(&body, |c: &Captures| {
        let Some(href) = attribute(&format!(" {}", c[1].trim()), "href") else { return c[0].to_string() };
        match suspicious(&href, &sort::text_of(&c[2])) {
            Some(why) => format!("<a data-warn=\"{why}\"{}>{}</a>", &c[1], &c[2]),
            None => c[0].to_string(),
        }
    });
    let paper = !css.trim().is_empty() || re!(r#"(?i)bgcolor=|background|[\s;"]color\s*:|color="#).is_match(&body);
    Clean { html: body.into_owned(), css, paper, trackers, hidden }
}
/// A style sheet that can load nothing and cannot leave the email.
fn style(css: &str) -> String {
    let css = re!(r"(?s)/\*.*?\*/|<!--|-->").replace_all(css, "");
    // A backslash can hide the words below.
    let css = css.replace(['\\', '<'], "");
    let css = re!(r"(?i)@(import|charset|namespace)[^;]*;").replace_all(&css, "");
    let css = re!(r"(?i)@font-face\s*\{[^}]*\}").replace_all(&css, "");
    let css = re!(r#"(?i)(url|image-set|image|src|expression)\s*\((\s*"[^"]*"\s*|\s*'[^']*'\s*|[^)]*)\)"#).replace_all(&css, "none");
    // Every email starts from its light form. The interface makes the dark one, the same way for all.
    let css = re!(r"(?i)\(\s*prefers-color-scheme\s*:\s*dark\s*\)").replace_all(&css, "(max-width:0px)");
    let css = re!(r"(?i)\(\s*prefers-color-scheme\s*:\s*light\s*\)").replace_all(&css, "(min-width:0px)");
    let css = re!(r"(?i)\bposition\s*:[^;}]*").replace_all(&css, "");
    let css = re!(r"(?i):(host|root)\b(\([^)]*\))?|::slotted").replace_all(&css, ".never");
    re!(r"(?i)(^|[\s,}>])(html|body)\b([\s,{.>])").replace_all(&css, "$1.letter$3").into_owned()
}
/// Why a link may not lead where it seems to: "other", "disguise" or "number".
pub fn suspicious(href: &str, text: &str) -> Option<&'static str> {
    let u = url::Url::parse(href).ok()?;
    if !matches!(u.scheme(), "http" | "https") {
        return None;
    }
    let host = match u.host()? {
        url::Host::Domain(d) => d.to_string(),
        _ => return Some("number"),
    };
    if !u.username().is_empty() {
        return Some("disguise");
    }
    // Letters of two alphabets in one name, such as a Cyrillic "a" in a bank's name.
    if host.split('.').any(|p| p.starts_with("xn--")) {
        let (name, _) = idna::domain_to_unicode(&host);
        if name.split('.').any(|p| p.chars().any(|c| c.is_ascii_alphabetic()) && p.chars().any(|c| !c.is_ascii() && !('\u{c0}'..='\u{24f}').contains(&c))) {
            return Some("disguise");
        }
    }
    let shown = re!(r"(?i)^\s*(?:https?://)?((?:[a-z0-9-]+\.)+[a-z]{2,})(?:[/:?]\S*)?\s*$").captures(text)?;
    (sort::owner(&shown[1]) != sort::owner(&host)).then_some("other")
}
/// The person's own email, tidied after a paste from elsewhere.
pub fn outgoing(html: &str) -> String {
    let h = SAFE.clean(html).to_string();
    re!(r#" class="[^"]*""#).replace_all(&h, "").into_owned()
}

/// Plain text as a page, with links that work.
pub fn plain(text: &str) -> String {
    let safe = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;");
    let linked = re!(r"https?://[^\s<>]*[^\s<>.,;:!?)\]}]").replace_all(&safe, r#"<a href="$0">$0</a>"#);
    linked.lines().map(|l| if l.trim().is_empty() { "<div><br></div>".to_string() } else { format!("<div dir=\"auto\">{l}</div>") }).collect()
}
/// A plain email for reading. Lines that were only broken for their length stay one paragraph, which translating needs.
pub fn lines(text: &str) -> String {
    let long = re!(r#"(?:[^<>]|<a [^>]*>|</a>){55,}</div><div dir="auto">"#);
    let (html, mut out, mut at) = (plain(text), String::new(), 0);
    while let Some(m) = long.find_at(&html, at) {
        let end = m.end() - r#"</div><div dir="auto">"#.len();
        let goes_on = html[m.end()..].starts_with(char::is_alphanumeric) && !html[..end].ends_with(['.', '!', '?', ':', ';', '؟']);
        out.push_str(&html[at..end]);
        // The next line may be a long one as well, so its beginning is looked at again.
        out.push_str(if goes_on { "<br>" } else { "</div>" });
        at = m.end() - if goes_on { 0 } else { r#"<div dir="auto">"#.len() };
    }
    out + &html[at..]
}
#[test]
fn broken_lines_stay_together() {
    let long = "This line is long enough that a mail program has broken it in";
    let d = |s: &str| format!("<div dir=\"auto\">{s}</div>");
    assert_eq!(lines(&format!("{long}\nthe middle.\nOmar")), d(&format!("{long}<br>the middle.")) + &d("Omar"));
    assert_eq!(lines(&format!("{long}.\nNext\n\nEnd")), d(&format!("{long}.")) + &d("Next") + "<div><br></div>" + &d("End"));
    assert_eq!(lines(&format!("{long}\n{long}\nthe middle.")), d(&format!("{long}<br>{long}<br>the middle.")));
    assert_eq!(lines("Hi\nOmar"), plain("Hi\nOmar"));
}
/// An email as the quote below an answer. Its own pictures travel along, trackers do not.
pub fn quote(raw: &[u8]) -> String {
    use base64::engine::general_purpose::STANDARD;
    let m = crate::letter::Mail::read(raw);
    let Some(h) = &m.html else { return plain(&m.text) };
    let body = SAFE.clean(h).to_string();
    image_tag()
        .replace_all(&body, |c: &Captures| {
            let src = attribute(&c[0], "src").unwrap_or_default();
            if let Some(cid) = src.strip_prefix("cid:") {
                return match crate::letter::inline(raw, cid) {
                    Some((mime, data)) if data.len() < 3 << 20 => re!(r#" src="[^"]*""#).replace(&c[0], regex::NoExpand(&format!(" src=\"data:{mime};base64,{}\"", STANDARD.encode(data)))).into_owned(),
                    _ => String::new(),
                };
            }
            if tiny(&c[0]) || reports(&src) { String::new() } else { c[0].to_string() }
        })
        .into_owned()
}
