//! Small decisions about emails: which group, how search reads them, what looks wrong.
use crate::letter::Mail;
use foldwing_shared::*;

macro_rules! re {
    ($s:expr) => {{
        static R: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| regex::Regex::new($s).unwrap());
        &*R
    }};
}
pub(crate) use re;

/// Lower case, and the Arabic ways to write one letter made equal, so that search finds them all.
pub fn plain(s: &str) -> String {
    s.chars()
        .filter(|c| !matches!(c, '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{640}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}'))
        .flat_map(|c| match c {
            'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
            'ى' => 'ي',
            'ة' => 'ه',
            'ؤ' => 'و',
            'ئ' => 'ي',
            '٠'..='٩' => char::from(b'0' + (c as u32 - '٠' as u32) as u8),
            c => c,
        }
        .to_lowercase())
        .collect()
}
/// What a person typed, as a question for the index. `from:`, `to:`, `subject:` and `file:` narrow it down.
pub fn search(text: &str) -> Option<String> {
    let words: Vec<String> = text
        .split_whitespace()
        .flat_map(|w| {
            let (column, w) = match w.split_once(':') {
                Some((k, v)) if !v.is_empty() => match k.to_lowercase().as_str() {
                    "from" => ("sender : ", v),
                    "to" => ("recipients : ", v),
                    "subject" => ("subject : ", v),
                    "file" => ("files : ", v),
                    _ => ("", w),
                },
                _ => ("", w),
            };
            plain(w).split(|c: char| !c.is_alphanumeric()).filter(|p| !p.is_empty()).map(|p| format!("{column}\"{p}\"*")).collect::<Vec<_>>()
        })
        .collect();
    (!words.is_empty()).then(|| words.join(" AND "))
}
/// The text of a page, one line for each block.
pub fn text_of(html: &str) -> String {
    let t = re!(r"(?is)<!--.*?-->|<(style|script|head|title)\b.*?</(style|script|head|title)\s*>").replace_all(html, "");
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    let t = re!(r"(?i)<li\b[^>]*>").replace_all(&t, "\n- ");
    let t = re!(r"(?i)<(br|/p|/div|/tr|/h[1-6]|/ul|/ol|/blockquote|/table)\b[^>]*>").replace_all(&t, "\n");
    let t = re!(r"(?i)</t[dh]>").replace_all(&t, " ");
    let t = re!(r"<[^>]*>").replace_all(&t, "");
    let t = entities(&t);
    let lines: Vec<String> = t.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
    re!(r"\n{3,}").replace_all(&lines.join("\n"), "\n\n").trim().to_string()
}
fn entities(s: &str) -> String {
    re!(r"&(#x?[0-9a-fA-F]+|[a-zA-Z]+[0-9]*);")
        .replace_all(s, |c: &regex::Captures| {
            let n = &c[1];
            if let Some(d) = n.strip_prefix('#') {
                let code = d.strip_prefix(['x', 'X']).map_or_else(|| d.parse().ok(), |h| u32::from_str_radix(h, 16).ok());
                return code.and_then(char::from_u32).map_or(String::new(), String::from);
            }
            match n {
                "nbsp" | "ensp" | "emsp" | "thinsp" => " ",
                "amp" => "&",
                "lt" => "<",
                "gt" => ">",
                "quot" => "\"",
                "apos" | "rsquo" | "lsquo" => "'",
                "ldquo" | "rdquo" => "\"",
                "ndash" | "mdash" => "-",
                "hellip" => "...",
                "copy" => "©",
                "reg" => "®",
                "euro" => "€",
                "bull" | "middot" => "·",
                "zwnj" | "zwj" | "shy" | "lrm" | "rlm" => "",
                _ => return c[0].to_string(),
            }
            .to_string()
        })
        .into_owned()
}
/// The first words, without the quoted email below an answer.
pub fn snippet(text: &str) -> String {
    let own: Vec<&str> = text.lines().take_while(|l| !l.starts_with("-----Original")).filter(|l| !l.starts_with('>')).collect();
    // Newsletters fill this space with invisible signs.
    let t: String = own.join(" ").chars().filter(|c| !matches!(c, '\u{200b}'..='\u{200f}' | '\u{34f}' | '\u{ad}' | '\u{feff}' | '\u{2007}')).collect();
    t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(180).collect()
}
/// What emails call a one-time code.
const CODE: &[&str] = &[
    "verification code", "security code", "one-time", "one time", "otp", "passcode", "login code", "log-in code", "sign-in code", "signin code", "access code", "authentication code", "confirmation code", "your code", "code is", "2fa",
    "رمز التحقق", "رمز التأكيد", "رمز الدخول", "رمز الأمان", "رمز المرور", "رمز المصادقة", "رمزك", "كود التحقق", "كود التفعيل", "رمز التفعيل", "لمرة واحدة",
    "código de verificación", "código de seguridad", "código de acceso", "código de confirmación", "un solo uso", "tu código", "su código",
    "código de verificação", "código de segurança", "código de confirmação", "uso único", "seu código",
    "code de vérification", "code de sécurité", "code de confirmation", "code de connexion", "code d'accès", "usage unique", "votre code", "ton code",
    "bestätigungscode", "sicherheitscode", "verifizierungscode", "einmalcode", "einmalpasswort", "anmeldecode", "zugangscode", "ihr code", "dein code",
    "codice di verifica", "codice di sicurezza", "codice di conferma", "codice di accesso", "codice monouso", "tuo codice",
];
/// Codes that are for shops and travel.
const OTHER: &[&str] = &["promo", "discount", "coupon", "voucher", "booking", "reservation", "order", "descuento", "reserva", "desconto", "réduction", "rabatt", "gutschein", "sconto", "خصم", "حجز", "رقم الطلب"];
/// The one-time code in an email, if it holds one.
pub fn code(subject: &str, text: &str) -> Option<String> {
    let c: Vec<char> = format!("{subject}\n{text}").chars().take(4000).map(|c| match c {
        '\u{660}'..='\u{669}' => char::from(b'0' + (c as u32 - 0x660) as u8),
        '\u{2019}' => '\'',
        '\u{a0}' => ' ',
        c => c,
    }).collect();
    let low: Vec<char> = c.iter().map(|c| c.to_lowercase().next().unwrap_or(*c)).collect();
    let at = |words: &[&str]| -> Vec<(usize, usize)> {
        words.iter().flat_map(|w| {
            let w: Vec<char> = w.chars().collect();
            low.windows(w.len()).enumerate().filter(|(i, x)| *x == w && (*i == 0 || !low[i - 1].is_alphanumeric())).map(|(i, _)| (i, i + w.len())).collect::<Vec<_>>()
        }).collect()
    };
    let (names, others) = (at(CODE), at(OTHER));
    let mut best: Option<(usize, String)> = None;
    let mut i = 0;
    while i < c.len() {
        if !c[i].is_ascii_alphanumeric() || i > 0 && (c[i - 1].is_alphanumeric() || "+/.@_#$€£-:".contains(c[i - 1]) && !(c[i - 1] == ':' || c[i - 1] == '-' && i > 1 && c[i - 2].is_ascii_uppercase())) {
            i += 1;
            continue;
        }
        let word = |from: usize| c[from..].iter().take_while(|c| c.is_ascii_alphanumeric()).count();
        let mut end = i + word(i);
        let digits = |a: usize, b: usize| c[a..b].iter().all(|c| c.is_ascii_digit());
        // Often written in two halves: 123 456 or 123-456.
        if digits(i, end) && (3..=4).contains(&(end - i)) && end < c.len() && " -".contains(c[end]) {
            let n = word(end + 1);
            if n == end - i && digits(end + 1, end + 1 + n) {
                end += 1 + n;
            }
        }
        let got: String = c[i..end].iter().filter(|c| c.is_ascii_alphanumeric()).collect();
        let n = got.len();
        let number = got.bytes().all(|b| b.is_ascii_digit());
        let mixed = n >= 5 && got.bytes().any(|b| b.is_ascii_digit()) && got.bytes().all(|b| b.is_ascii_digit() || b.is_ascii_uppercase());
        // A web address, an amount, a date or a time goes on behind it.
        let goes_on = c.get(end).is_some_and(|x| "/@_%:$€£".contains(*x) || ".,-".contains(*x) && c.get(end + 1).is_some_and(|y| y.is_alphanumeric()));
        let year = n == 4 && (got.starts_with("19") || got.starts_with("20"));
        if (4..=8).contains(&n) && (number || mixed) && !goes_on {
            let near = |l: &[(usize, usize)], before: usize, after: usize| l.iter().filter_map(|&(a, b)| if b <= i { (i - b <= before).then_some(i - b) } else { (a >= end && a - end <= after).then(|| 2 * (a - end) + 5) }).min();
            // A year only counts right behind the name of the code.
            if let Some(d) = near(&names, if year { 12 } else { 160 }, if year || mixed && !number { 0 } else { 60 })
                && near(&others, 20, 0).is_none()
                && best.as_ref().is_none_or(|b| d < b.0)
            {
                best = Some((d, got));
            }
        }
        i = end;
    }
    best.map(|b| b.1)
}
#[test]
fn codes() {
    for (subject, text, want) in [
        ("Your verification code", "Hi Layla,\n\n482913\n\nIt ends in 10 minutes.", "482913"),
        ("Sign in", "Use 123 456 as your one-time code. Call +966 11 234 5678 for help.", "123456"),
        ("G-551204 is your verification code", "", "551204"),
        ("Login", "Your code is: F7K2QD. Sent on 2027-01-01.", "F7K2QD"),
        ("رمز التحقق", "رمز التحقق الخاص بك هو ٤٨٢٩١٣ وصالح لمدة 5 دقائق", "482913"),
        ("Código", "Tu código de verificación es 0042.", "0042"),
        ("Connexion", "Voici votre code : 77 1234", "1234"),
        ("Anmeldung", "Dein Code: 903-118", "903118"),
        ("PIN", "Your security code is 2024", "2024"),
    ] {
        assert_eq!(code(subject, text).as_deref(), Some(want), "{subject}");
    }
    for (subject, text) in [
        ("Invoice 20931", "Your order 882731 costs 1200.50 SAR. Call +966112345678."),
        ("Sale", "Your code is waiting: use discount code SAVE2027"),
        ("Booking", "Your booking code is ABC1234"),
        ("Meeting", "Let us meet on 12/05/2027 at 14:30, room 4021."),
        ("Your security code was changed in 2026", "If this was not you, open https://x.test/reset/889921"),
    ] {
        assert_eq!(code(subject, text), None, "{subject}");
    }
}
/// A name that is safe to save under on every system.
pub fn file_name(n: &str) -> String {
    let n: String = n.chars().map(|c| if c.is_control() || "/\\:*?\"<>|".contains(c) { '_' } else { c }).filter(|c| !matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')).collect();
    let n = n.trim().trim_matches('.').trim();
    if n.is_empty() { "file".into() } else { n.chars().rev().take(150).collect::<Vec<_>>().into_iter().rev().collect() }
}
pub fn file_kind(name: &str, mime: &str) -> Sort {
    let end = name.rsplit('.').next().unwrap_or("").to_lowercase();
    match end.as_str() {
        _ if mime.starts_with("image/") => Sort::Pictures,
        "png" | "jpg" | "jpeg" | "gif" | "webp" | "heic" | "svg" => Sort::Pictures,
        "pdf" | "doc" | "docx" | "odt" | "rtf" | "txt" | "md" | "pages" | "ppt" | "pptx" | "odp" => Sort::Documents,
        "xls" | "xlsx" | "csv" | "ods" | "numbers" | "xlsm" => Sort::Sheets,
        _ if mime == "application/pdf" => Sort::Documents,
        _ => Sort::Other,
    }
}

/// People first, and machines in their own groups.
pub fn group(m: &Mail, bulk: bool, machine: bool) -> Group {
    let subject = plain(&m.subject);
    let who = m.from.email.to_lowercase();
    let name = who.split('@').next().unwrap_or("");
    let robot = re!(r"no.?reply|do.?not.?reply|notification|^(alerts?|mailer.daemon|postmaster|bounces?|system|automated|updates?|security|accounts?-noreply)$").is_match(name);
    let money = re!(r"\b(receipt|invoice|order|payment|purchase|shipped|delivered|delivery|refund|booking|itinerary|recibo|factura|pedido|pago|compra|envio|reserva|fatura|pagamento|encomenda|recu|facture|commande|paiement|livraison|reservation|rechnung|bestellung|zahlung|lieferung|buchung|ricevuta|fattura|ordine|pagamento|spedizione|prenotazione)\b|ايصال|فاتوره|طلبك|دفع|شحن|توصيل|حجز|سداد|عمليه شراء").is_match(&strip(&subject));
    let shop = re!(r"^(orders?|billing|invoices?|receipts?|payments?|shipping|shipment|auto-confirm)").is_match(name);
    if (robot || bulk || machine || shop) && (money || shop) {
        Group::Receipts
    } else if bulk {
        Group::News
    } else if robot || machine {
        Group::Notices
    } else {
        Group::People
    }
}
/// Latin letters without their accents.
fn strip(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c => c,
        })
        .collect()
}
/// The last two parts of a domain, or three for places like com.sa.
pub fn owner(domain: &str) -> String {
    let d = domain.trim_end_matches('.').to_lowercase();
    let p: Vec<&str> = d.split('.').collect();
    let n = if p.len() > 2 && p[p.len() - 1].len() == 2 && matches!(p[p.len() - 2], "com" | "co" | "gov" | "edu" | "org" | "net" | "ac" | "sch" | "med") { 3 } else { 2 };
    p[p.len().saturating_sub(n)..].join(".")
}
pub fn domain(email: &str) -> String {
    email.rsplit('@').next().map(owner).unwrap_or_default()
}
pub fn warnings(m: &Mail, namesake: Option<String>) -> Vec<Warning> {
    let mut w = vec![];
    if let Some(a) = re!(r"[\w.+-]+@[\w-]+\.[\w.-]+").find(&m.from.name)
        && domain(a.as_str()) != domain(&m.from.email)
    {
        w.push(Warning::NameLies(m.from.email.clone()));
    }
    if let Some(a) = namesake {
        w.push(Warning::Lookalike(a));
    }
    if m.group == Group::People
        && let Some(r) = m.reply.first()
        && domain(&r.email) != domain(&m.from.email)
    {
        w.push(Warning::ReplyElsewhere(r.email.clone()));
    }
    if m.forged {
        w.push(Warning::NotProven);
    }
    w
}
pub fn matches(r: &Rule, m: &Mail) -> bool {
    let want = plain(r.contains.trim());
    let p = |v: &[Person]| v.iter().map(|p| format!("{} {}", p.name, p.email)).collect::<Vec<_>>().join(" ");
    let have = match r.part {
        Part::From => p(std::slice::from_ref(&m.from)),
        Part::To => p(&[m.to.clone(), m.cc.clone()].concat()),
        Part::Subject => m.subject.clone(),
        Part::Text => format!("{} {}", m.subject, m.text),
    };
    !want.is_empty() && plain(&have).contains(&want)
}
