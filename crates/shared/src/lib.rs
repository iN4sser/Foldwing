//! What the engine and the interface say to each other.
pub mod text;
pub mod tint;
pub use text::{Lang, Tx};

use serde::{Deserialize, Serialize};

pub const REPO: &str = "https://github.com/iN4sser/Foldwing";
pub const DAY: i64 = 86400;
pub const PAGE: usize = 60;
pub const ACCENTS: [&str; 6] = ["sky", "fern", "plum", "coral", "amber", "slate"];

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Empty means the language of the system.
    pub lang: String,
    /// auto, light or dark
    pub theme: String,
    pub accent: String,
    pub compact: bool,
    /// Show pictures from the internet at once. Trackers are removed either way.
    pub images: bool,
    /// In the dark theme, emails with light colors of their own are shown dark as well.
    pub dark_mail: bool,
    /// Show the signs of companies, fetched from their own websites. Off at first, as a website learns of the visit.
    pub faces: bool,
    /// The language emails were last translated into. Empty means the language of the app.
    pub translate_to: String,
    /// Sort the inbox into people, newsletters, receipts and notices.
    pub focus: bool,
    /// Seconds to take a sent email back.
    pub undo: u32,
    /// Days of full emails to keep on this computer. 0 keeps everything.
    pub keep: u32,
    /// Days without an answer before a reminder. 0 reminds only when asked.
    pub follow: u32,
    pub notify: bool,
    /// Only people, not newsletters, receipts and notices.
    pub people_only: bool,
    /// Keep receiving while the window is closed.
    pub stay: bool,
    pub updates: bool,
    /// A Microsoft registration of the person's own company, in place of the built-in one.
    pub microsoft_id: String,
}
impl Default for Settings {
    fn default() -> Self {
        Settings {
            lang: "".into(),
            theme: "auto".into(),
            accent: "sky".into(),
            compact: false,
            images: false,
            dark_mail: true,
            faces: false,
            translate_to: "".into(),
            focus: true,
            undo: 10,
            keep: 365,
            follow: 0,
            notify: true,
            people_only: false,
            stay: true,
            updates: true,
            microsoft_id: "".into(),
        }
    }
}

/// Keeps work and personal mail apart.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Profile {
    pub id: i64,
    pub name: String,
    pub color: String,
    /// Notify only on `days` between `from` and `to`, in minutes after midnight.
    pub hours: bool,
    pub from: u32,
    pub to: u32,
    /// Sunday first.
    pub days: [bool; 7],
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum Security {
    #[default]
    Tls,
    StartTls,
    /// Only allowed for a server on this computer.
    Plain,
}
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct Server {
    pub host: String,
    pub port: u16,
    pub security: Security,
}
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum Kind {
    /// IMAP and SMTP with a password.
    #[default]
    Password,
    /// IMAP and SMTP, signed in on Google's page.
    Google,
    /// Microsoft Graph, signed in on Microsoft's page.
    Microsoft,
}
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Account {
    pub id: i64,
    pub profile: i64,
    pub kind: Kind,
    pub email: String,
    /// The name others see.
    pub name: String,
    /// The name to sign in with, often the address.
    pub user: String,
    pub signature: String,
    pub imap: Server,
    pub smtp: Server,
    /// A shared mailbox is opened with the sign-in of this account.
    pub owner: Option<i64>,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Status {
    pub account: i64,
    pub busy: bool,
    /// Emails whose text still has to be downloaded.
    pub left: u32,
    /// Empty when all is well, otherwise a code for `text::error`.
    pub error: String,
}

/// What Foldwing found out about an address.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Found {
    pub kind: Kind,
    pub imap: Server,
    pub smtp: Server,
    pub user: String,
    /// The settings are a guess, so the person should look at them.
    pub guess: bool,
    /// The page that explains or creates an app password.
    pub help: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Role {
    #[default]
    Normal,
    Inbox,
    Sent,
    Drafts,
    Archive,
    Junk,
    Trash,
    /// Gmail's "All Mail".
    All,
}
impl Role {
    pub const EVERY: [Role; 8] = [Role::Normal, Role::Inbox, Role::Sent, Role::Drafts, Role::Archive, Role::Junk, Role::Trash, Role::All];
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Folder {
    pub id: i64,
    pub account: i64,
    /// As the server has it, with the folders above it, divided by `NEST`.
    pub name: String,
    pub role: Role,
    pub unread: u32,
}
pub const NEST: char = '\u{1f}';
/// One line of the list of folders.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Branch {
    /// None if the server only has folders below this name.
    pub folder: Option<Folder>,
    pub path: String,
    pub depth: usize,
    /// Others are below it.
    pub parent: bool,
}
/// The folders of one account as a tree: the usual ones first, the others by name.
pub fn tree(folders: &[Folder]) -> Vec<Branch> {
    let mut all = std::collections::BTreeMap::<Vec<&str>, Option<&Folder>>::new();
    for f in folders {
        let path: Vec<&str> = f.name.split(NEST).collect();
        for n in 1..path.len() {
            all.entry(path[..n].to_vec()).or_default();
        }
        all.insert(path, Some(f));
    }
    let rank = |p: &[&str]| all.get(p).copied().flatten().map_or(9, |f| match f.role {
        Role::Inbox => 0,
        Role::Drafts => 1,
        Role::Sent => 2,
        Role::Archive => 3,
        Role::All => 4,
        Role::Junk => 5,
        Role::Trash => 6,
        Role::Normal => 9,
    });
    let mut list: Vec<_> = all.iter().map(|(p, f)| ((1..=p.len()).map(|n| (rank(&p[..n]), p[n - 1].to_lowercase(), p[n - 1])).collect::<Vec<_>>(), p, f)).collect();
    list.sort_by(|a, b| a.0.cmp(&b.0));
    list.iter()
        .map(|(_, p, f)| Branch { folder: f.cloned(), path: p.join("\u{1f}"), depth: p.len() - 1, parent: all.keys().any(|k| k.len() > p.len() && k.starts_with(p)) })
        .collect()
}
#[test]
fn folders_keep_their_places() {
    let f = |id, name: &str, role| Folder { id, name: name.into(), role, ..Default::default() };
    let t = tree(&[f(1, "zebra", Role::Normal), f(2, "Work\u{1f}2026", Role::Normal), f(3, "Deleted Items", Role::Trash), f(4, "Inbox\u{1f}Team", Role::Normal), f(5, "Inbox", Role::Inbox), f(6, "Alpha", Role::Normal)]);
    let t: Vec<_> = t.iter().map(|b| (b.path.rsplit(NEST).next().unwrap(), b.depth, b.parent, b.folder.as_ref().map(|f| f.id))).collect();
    assert_eq!(t, [("Inbox", 0, true, Some(5)), ("Team", 1, false, Some(4)), ("Deleted Items", 0, false, Some(3)), ("Alpha", 0, false, Some(6)), ("Work", 0, true, None), ("2026", 1, false, Some(2)), ("zebra", 0, false, Some(1))]);
}
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct Label {
    pub id: i64,
    pub name: String,
    pub color: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Group {
    #[default]
    People,
    News,
    Receipts,
    Notices,
}
impl Group {
    pub const EVERY: [Group; 4] = [Group::People, Group::News, Group::Receipts, Group::Notices];
}

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub enum Place {
    #[default]
    Inbox,
    Pinned,
    Snoozed,
    FollowUp,
    Sent,
    Archive,
    Junk,
    Trash,
    Folder(i64),
    Label(i64),
    Everywhere,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Query {
    pub profile: Option<i64>,
    pub account: Option<i64>,
    pub place: Place,
    pub group: Option<Group>,
    pub text: String,
    pub unread: bool,
    pub skip: usize,
}
/// One conversation in a list.
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct Row {
    pub id: i64,
    pub account: i64,
    /// The email whose sender's picture stands for the conversation.
    pub face: Option<i64>,
    pub people: String,
    pub subject: String,
    pub snippet: String,
    pub date: i64,
    pub count: u32,
    pub unread: bool,
    pub pinned: bool,
    pub files: bool,
    pub labels: Vec<i64>,
    /// Waiting for an answer since this time.
    pub waiting: Option<i64>,
    pub snoozed: Option<i64>,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Counts {
    /// Unread conversations in the inbox, for each of `Group::EVERY`.
    pub groups: [u32; 4],
    pub follow: u32,
    pub snoozed: u32,
    pub drafts: u32,
    pub outbox: u32,
}
#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub struct Person {
    pub name: String,
    pub email: String,
}
impl Person {
    pub fn show(&self) -> &str {
        if self.name.is_empty() { &self.email } else { &self.name }
    }
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct FileInfo {
    pub id: i64,
    pub name: String,
    pub mime: String,
    pub size: u64,
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Warning {
    /// The name shows another address than the real one.
    NameLies(String),
    /// Same name as someone the person knows, but a new address.
    Lookalike(String),
    /// Answers would go to another domain.
    ReplyElsewhere(String),
    /// The mail server could not confirm the sender.
    NotProven,
}
/// One email of an open conversation.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Letter {
    pub id: i64,
    pub account: i64,
    pub from: Person,
    pub reply: Vec<Person>,
    pub to: Vec<Person>,
    pub cc: Vec<Person>,
    pub date: i64,
    pub subject: String,
    pub snippet: String,
    pub unread: bool,
    pub mine: bool,
    /// The full email is on this computer.
    pub ready: bool,
    pub html: String,
    pub css: String,
    /// The email brings its own colors, so it needs white paper.
    pub paper: bool,
    /// The language it is written in, such as "fr". Empty if it is none the app can translate.
    pub lang: String,
    pub files: Vec<FileInfo>,
    pub trackers: u32,
    /// Pictures on the internet that are not shown.
    pub hidden: u32,
    pub warnings: Vec<Warning>,
    pub unsubscribe: bool,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Thread {
    pub row: Row,
    pub letters: Vec<Letter>,
    pub inbox: bool,
    pub group: Group,
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Act {
    Read(bool),
    Pin(bool),
    Archive,
    Trash,
    Junk,
    Inbox,
    Move(i64),
    Label(i64, bool),
    /// Until this time. 0 ends it.
    Snooze(i64),
    /// Sort this sender into another group from now on.
    Group(Group),
    /// Remind after this many days without an answer. 0 ends it.
    Follow(u32),
}

#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Upload {
    pub name: String,
    pub path: String,
    pub size: u64,
    /// A file of an email that is being forwarded.
    pub file: Option<i64>,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Draft {
    pub id: i64,
    pub account: i64,
    pub to: Vec<Person>,
    pub cc: Vec<Person>,
    pub bcc: Vec<Person>,
    pub subject: String,
    pub html: String,
    pub files: Vec<Upload>,
    /// The email this one answers.
    pub answers: Option<i64>,
    /// Days to wait for an answer before a reminder. 0 is off.
    pub follow: u32,
    pub changed: i64,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Outgoing {
    pub id: i64,
    pub draft: Draft,
    pub at: i64,
    /// Empty while it waits.
    pub error: String,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Template {
    pub id: i64,
    pub name: String,
    pub subject: String,
    pub html: String,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Part {
    #[default]
    From,
    To,
    Subject,
    Text,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Rule {
    pub id: i64,
    pub part: Part,
    pub contains: String,
    pub actions: Vec<Act>,
}
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum Sort {
    #[default]
    Any,
    Pictures,
    Documents,
    Sheets,
    Other,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Attachment {
    pub file: FileInfo,
    pub thread: i64,
    pub from: String,
    pub subject: String,
    pub date: i64,
}
/// Automatic replies, kept by Microsoft 365.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Away {
    pub on: bool,
    pub inside: String,
    pub outside: String,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Release {
    pub version: String,
    pub notes: String,
    /// The app can install it by itself.
    pub automatic: bool,
}
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Start {
    pub settings: Settings,
    pub locale: String,
    pub version: String,
    pub profiles: Vec<Profile>,
    pub accounts: Vec<Account>,
    pub folders: Vec<Folder>,
    pub labels: Vec<Label>,
    pub statuses: Vec<Status>,
    /// Which sign-in pages work in this build: Google, Microsoft.
    pub signin: [bool; 2],
}
/// A notification. Without conversations it is only a try.
#[derive(Clone, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct Note {
    pub threads: Vec<i64>,
    pub title: String,
    pub text: String,
    /// The beginning of the email.
    pub more: String,
    /// A one-time code to copy.
    pub code: Option<String>,
    /// About an email that can be marked as read, not a reminder.
    pub unread: bool,
}
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Event {
    /// Emails or folders changed.
    Changed,
    Status(Status),
    Sent(i64),
    NotSent(i64, String),
    Notify(Note),
    Progress(f32),
    /// How much of a language has arrived.
    Learning(f32),
}

/// Everything the interface can ask for. The answer is named behind each line.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Ask {
    Start,                                                   // Start
    SaveSettings(Settings),                                  // ()
    Counts(Query),                                           // Counts
    List(Query),                                             // Vec<Row>
    /// The conversation, whether to show pictures, and where the interface finds them.
    Open { thread: i64, images: bool, base: String },        // Thread
    Act { threads: Vec<i64>, act: Act },                     // ()
    Discover(String),                                        // Found
    AddPassword { account: Account, password: String },      // i64
    AddSignIn { kind: Kind, email: String, profile: i64 },   // i64
    CancelSignIn,                                            // ()
    AddShared { owner: i64, email: String },                 // i64
    SaveAccount(Account),                                    // ()
    RemoveAccount(i64),                                      // ()
    SaveProfile(Profile),                                    // i64
    RemoveProfile(i64),                                      // ()
    SaveLabel(Label),                                        // i64
    RemoveLabel(i64),                                        // ()
    Templates,                                               // Vec<Template>
    SaveTemplate(Template),                                  // i64
    RemoveTemplate(i64),                                     // ()
    Rules,                                                   // Vec<Rule>
    SaveRule(Rule),                                          // i64
    RemoveRule(i64),                                         // ()
    Drafts,                                                  // Vec<Draft>
    SaveDraft(Draft),                                        // i64
    RemoveDraft(i64),                                        // ()
    /// At this time, or 0 for now.
    Send { draft: Draft, at: i64 },                          // i64
    Outbox,                                                  // Vec<Outgoing>
    /// Takes an email back from the outbox and makes it a draft again.
    Unsend(i64),                                             // Draft
    Retry(i64),                                              // ()
    People(String),                                          // Vec<Person>
    Attachments { text: String, sort: Sort, skip: usize },   // Vec<Attachment>
    Unsubscribe(i64),                                        // String, a page to open, or empty
    Away(i64),                                               // Away
    SetAway { account: i64, away: Away },                    // ()
    /// The text of an email, ready to be quoted below an answer.
    Quote(i64),                                              // String
    /// Bytes still to download for translating with these pairs, such as "fr-en".
    Languages(Vec<String>),                                  // u64
    Learn(Vec<String>),                                      // ()
    /// Bytes the downloaded languages take.
    Learned,                                                 // u64
    Forget,                                                  // ()
    SyncNow,                                                 // ()
}
