//! Calls into the app, and what every page shares.
use foldwing_shared::{text::*, *};
use leptos::prelude::*;
use serde::{Serialize, de::DeserializeOwned};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(cmd: &str, args: JsValue) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], js_name = convertFileSrc, catch)]
    fn convert(path: &str, protocol: &str) -> Result<JsValue, JsValue>;
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "event"], js_name = listen, catch)]
    async fn listen_js(event: &str, f: &Closure<dyn FnMut(JsValue)>) -> Result<JsValue, JsValue>;
}
/// Calls a command of the app itself. Errors are codes for `text::error`.
pub async fn call<T: DeserializeOwned>(cmd: &str, args: impl Serialize) -> Result<T, String> {
    let s = serde_wasm_bindgen::Serializer::json_compatible();
    let args = args.serialize(&s).map_err(|_| "unknown")?;
    let value = invoke(cmd, args).await.map_err(|e| e.as_string().unwrap_or("unknown".into()))?;
    serde_wasm_bindgen::from_value(value).map_err(|e| {
        leptos::logging::error!("{cmd}: {e}");
        "unknown".into()
    })
}
/// Calls a command that answers with a file.
pub async fn raw(cmd: &str, args: impl Serialize) -> Result<JsValue, String> {
    let args = args.serialize(&serde_wasm_bindgen::Serializer::json_compatible()).map_err(|_| "unknown")?;
    invoke(cmd, args).await.map_err(|e| e.as_string().unwrap_or("unknown".into()))
}
/// Asks the engine.
pub async fn ask<T: DeserializeOwned>(ask: Ask) -> Result<T, String> {
    call("ask", serde_json::json!({ "ask": ask })).await
}
/// Listens for the whole life of the app.
pub fn listen<T: DeserializeOwned + 'static>(event: &'static str, mut f: impl FnMut(T) + 'static) {
    let c = Closure::<dyn FnMut(JsValue)>::new(move |e: JsValue| {
        let p = js_sys::Reflect::get(&e, &"payload".into()).unwrap_or_default();
        if let Ok(v) = serde_wasm_bindgen::from_value(p) {
            f(v)
        }
    });
    spawn(async move {
        let _ = listen_js(event, &c).await;
        c.forget();
    });
}
pub fn spawn(f: impl Future<Output = ()> + 'static) {
    leptos::task::spawn_local(f)
}
pub async fn wait(ms: u32) {
    gloo_timers::future::TimeoutFuture::new(ms).await
}
/// Where the pictures inside emails come from.
pub fn pictures() -> String {
    convert("", "letter").ok().and_then(|v| v.as_string()).unwrap_or_default()
}
/// An address as a part of a path.
pub fn b64(s: &str) -> String {
    let bytes: String = s.bytes().map(char::from).collect();
    window().btoa(&bytes).unwrap_or_default().replace('+', "-").replace('/', "_").replace('=', "")
}
pub fn now() -> i64 {
    (js_sys::Date::now() / 1000.) as i64
}
pub fn value(e: &leptos::ev::Event) -> String {
    event_target_value(e)
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Page {
    Mail,
    Files,
    Drafts,
    Outbox,
    Settings,
}
#[derive(Clone, PartialEq)]
pub enum Back {
    Act(Vec<i64>, Act),
    Unsend(i64),
}
#[derive(Clone, PartialEq, Default)]
pub struct Toast {
    pub bad: bool,
    pub text: String,
    pub back: Option<Back>,
}
#[derive(Clone, Copy)]
pub struct Ctx {
    pub start: RwSignal<Start>,
    pub lang: Memo<Lang>,
    pub page: RwSignal<Page>,
    pub query: RwSignal<Query>,
    pub rows: RwSignal<Vec<Row>>,
    /// The list has loaded once for this query.
    pub loaded: RwSignal<bool>,
    pub more: RwSignal<bool>,
    pub counts: RwSignal<Counts>,
    pub open: RwSignal<Option<i64>>,
    pub thread: RwSignal<Option<Thread>>,
    pub images: RwSignal<bool>,
    pub picked: RwSignal<Vec<i64>>,
    pub draft: RwSignal<Option<Draft>>,
    pub toast: RwSignal<Option<Toast>>,
    /// The sheet for a new account.
    pub adding: RwSignal<bool>,
    pub keys: RwSignal<bool>,
    pub side: RwSignal<bool>,
    pub fly: RwSignal<bool>,
    /// Files dropped on the window, for the open composer.
    pub drops: RwSignal<Vec<Upload>>,
    pub release: RwSignal<Option<Release>>,
    pub progress: RwSignal<Option<f32>>,
    /// Counts up when emails have changed.
    pub changed: RwSignal<u32>,
    /// The system itself is dark.
    pub night: RwSignal<bool>,
    pub printing: RwSignal<bool>,
    /// How much of a language has arrived.
    pub learning: RwSignal<Option<f32>>,
}
pub fn ctx() -> Ctx {
    expect_context()
}
impl Ctx {
    pub fn t(self, t: Tx) -> &'static str {
        t.get(self.lang.get())
    }
    pub fn fill(self, t: Tx, with: &str) -> String {
        self.t(t).replace("{}", with)
    }
    pub fn settings(self) -> Settings {
        self.start.with(|s| s.settings.clone())
    }
    /// Emails are shown in dark colors now.
    pub fn dark_mail(self) -> bool {
        !self.printing.get() && self.start.with(|s| s.settings.dark_mail && (s.settings.theme == "dark" || s.settings.theme == "auto" && self.night.get()))
    }
    pub fn settings_now(self) -> Settings {
        self.start.with_untracked(|s| s.settings.clone())
    }
    pub fn change(self, f: impl FnOnce(&mut Settings)) {
        self.start.update(|s| f(&mut s.settings));
        let s = self.start.with_untracked(|s| s.settings.clone());
        spawn(async move {
            self.check(ask::<()>(Ask::SaveSettings(s.clone())).await);
            let _ = call::<()>("dress", serde_json::json!({ "theme": s.theme })).await;
            self.refresh().await;
        });
    }
    /// Loads accounts, folders and labels again.
    pub async fn refresh(self) {
        if let Ok(s) = ask::<Start>(Ask::Start).await
            && self.start.with_untracked(|o| *o != s)
        {
            self.start.set(s);
        }
    }
    pub fn say(self, t: Tx) {
        self.show(Toast { text: t.get(self.lang.get_untracked()).into(), ..Default::default() }, 2600);
    }
    pub fn fail(self, code: &str) {
        if code != "cancelled" {
            self.show(Toast { bad: true, text: error(code, self.lang.get_untracked()).into(), back: None }, 9000);
        }
    }
    pub fn show(self, t: Toast, ms: u32) {
        self.toast.set(Some(t.clone()));
        spawn(async move {
            wait(ms).await;
            if self.toast.with_untracked(|o| o.as_ref() == Some(&t)) {
                self.toast.set(None);
            }
        });
    }
    /// Reports an error and returns the value of a success.
    pub fn check<T>(self, r: Result<T, String>) -> Option<T> {
        r.map_err(|e| self.fail(&e)).ok()
    }
    pub fn go(self, page: Page) {
        self.page.set(page);
        self.side.set(false);
        self.close();
    }
    pub fn visit(self, f: impl FnOnce(&mut Query)) {
        self.page.set(Page::Mail);
        self.side.set(false);
        self.close();
        self.query.update(|q| {
            f(q);
            q.skip = 0;
        });
    }
    /// The role of the folder that is shown, if it is one of a single account.
    pub fn role(self) -> Option<Role> {
        let Place::Folder(f) = self.query.with(|q| q.place.clone()) else { return None };
        self.start.with(|s| s.folders.iter().find(|x| x.id == f).map(|f| f.role))
    }
    /// All inboxes, or the one of an account.
    pub fn at_inbox(self) -> bool {
        self.query.with(|q| q.place == Place::Inbox) || self.role() == Some(Role::Inbox)
    }
    pub fn close(self) {
        self.open.set(None);
        self.thread.set(None);
        self.picked.set(vec![]);
    }
    pub fn read(self, id: i64) {
        self.images.set(false);
        self.picked.set(vec![]);
        if self.open.get_untracked() != Some(id) {
            self.thread.set(None);
        }
        self.open.set(Some(id));
        spawn(async move {
            self.reread(true).await;
        });
    }
    pub async fn reread(self, first: bool) {
        let Some(id) = self.open.get_untracked() else { return };
        let r = ask::<Thread>(Ask::Open { thread: id, images: self.images.get_untracked(), base: pictures() }).await;
        // The person may have gone on meanwhile.
        if self.open.get_untracked() != Some(id) {
            return;
        }
        match r {
            Ok(t) => {
                let unread = first && t.row.unread;
                if self.thread.with_untracked(|o| o.as_ref() != Some(&t)) {
                    self.thread.set(Some(t));
                }
                if unread {
                    let _ = ask::<()>(Ask::Act { threads: vec![id], act: Act::Read(true) }).await;
                }
            }
            // Joined with another conversation, or deleted elsewhere.
            Err(_) => self.close(),
        }
    }
    /// The next conversation below the open one, or the one above at the end.
    fn neighbor(self, gone: &[i64]) -> Option<i64> {
        self.rows.with_untracked(|r| {
            let at = r.iter().position(|r| gone.contains(&r.id))?;
            r[at..].iter().find(|r| !gone.contains(&r.id)).or(r[..at].last()).map(|r| r.id)
        })
    }
    pub fn act(self, threads: Vec<i64>, act: Act) {
        if threads.is_empty() {
            return;
        }
        let inbox = untrack(|| self.at_inbox());
        let leaves = matches!(act, Act::Archive | Act::Trash | Act::Junk | Act::Move(_) | Act::Inbox | Act::Snooze(1..));
        let back = match act {
            Act::Snooze(1..) => Some(Act::Snooze(0)),
            Act::Archive | Act::Trash | Act::Junk | Act::Move(_) if inbox => Some(Act::Inbox),
            _ => None,
        };
        let text = match act {
            Act::Archive => Some(D_ARCHIVED),
            Act::Trash => Some(D_TRASHED),
            Act::Snooze(1..) => Some(D_SNOOZED),
            _ if leaves => Some(D_MOVED),
            _ => None,
        };
        let next = self.neighbor(&threads);
        spawn(async move {
            if self.check(ask::<()>(Ask::Act { threads: threads.clone(), act: act.clone() }).await).is_none() {
                return;
            }
            if leaves {
                self.rows.update(|r| r.retain(|r| !threads.contains(&r.id)));
                self.picked.set(vec![]);
                if self.open.get_untracked().is_some_and(|o| threads.contains(&o)) {
                    match next.filter(|_| wide()) {
                        Some(n) => self.read(n),
                        None => self.close(),
                    }
                }
            } else {
                self.reread(false).await;
            }
            if let Some(t) = text {
                self.show(Toast { bad: false, text: t.get(self.lang.get_untracked()).into(), back: back.map(|b| Back::Act(threads, b)) }, 7000);
            }
        });
    }
    /// What the keys and the bar work on: the picked ones, or the open one.
    pub fn targets(self) -> Vec<i64> {
        let p = self.picked.get_untracked();
        if p.is_empty() { self.open.get_untracked().into_iter().collect() } else { p }
    }
    pub fn link(self, url: String) {
        spawn(async move {
            self.check(call::<()>("open_link", serde_json::json!({ "url": url })).await);
        });
    }
    /// The profile's own name, or the built-in one in the person's language.
    pub fn profile_name(self, p: &Profile) -> String {
        match p.name.as_str() {
            "personal" => self.t(PERSONAL).into(),
            "work" => self.t(WORK).into(),
            n => n.into(),
        }
    }
    /// The account to write from: the one in view, or the first.
    pub fn sender(self) -> i64 {
        let q = self.query.get_untracked();
        self.start.with_untracked(|s| q.account.or_else(|| s.accounts.iter().find(|a| Some(a.profile) == q.profile).map(|a| a.id)).or(s.accounts.first().map(|a| a.id)).unwrap_or(0))
    }
    pub fn dropped(self) -> Option<Vec<Upload>> {
        let v = self.drops.get();
        (!v.is_empty()).then(|| {
            self.drops.set(vec![]);
            v
        })
    }
    pub fn compose(self, mut d: Draft) {
        if d.account == 0 {
            d.account = self.sender();
        }
        if d.id == 0 {
            d.follow = self.start.with_untracked(|s| s.settings.follow);
        }
        self.draft.set(Some(d));
    }
}
pub fn wide() -> bool {
    window().inner_width().ok().and_then(|w| w.as_f64()).unwrap_or(1000.) > 860.
}

fn locale(l: Lang) -> String {
    // Arabic text with the digits that emails use, and the calendar that emails use.
    if l == Lang::Ar { "ar-u-nu-latn-ca-gregory".into() } else { l.code().into() }
}
fn date(ts: i64, l: Lang, options: serde_json::Value) -> String {
    let d = js_sys::Date::new(&(ts as f64 * 1000.).into());
    let o = options.serialize(&serde_wasm_bindgen::Serializer::json_compatible()).unwrap_or_default();
    d.to_locale_string(&locale(l), &o).into()
}
/// Short, for lists: the time today, then the day, then the date.
pub fn when(ts: i64, l: Lang) -> String {
    let (d, n) = (js_sys::Date::new(&(ts as f64 * 1000.).into()), js_sys::Date::new_0());
    let same = |a: u32, b: u32| a == b;
    if same(d.get_full_year(), n.get_full_year()) && d.get_month() == n.get_month() && d.get_date() == n.get_date() {
        date(ts, l, serde_json::json!({"hour": "numeric", "minute": "2-digit"}))
    } else if now() - ts < 6 * DAY && ts < now() {
        date(ts, l, serde_json::json!({"weekday": "short"}))
    } else if d.get_full_year() == n.get_full_year() {
        date(ts, l, serde_json::json!({"day": "numeric", "month": "short"}))
    } else {
        date(ts, l, serde_json::json!({"day": "numeric", "month": "numeric", "year": "numeric"}))
    }
}
pub fn full(ts: i64, l: Lang) -> String {
    date(ts, l, serde_json::json!({"weekday": "short", "day": "numeric", "month": "short", "year": "numeric", "hour": "numeric", "minute": "2-digit"}))
}
pub fn size(b: u64) -> String {
    match b {
        0..1024 => format!("{b} B"),
        1024..1048576 => format!("{} KB", b / 1024),
        _ => format!("{:.1} MB", b as f64 / 1048576.),
    }
}
/// This day plus `days`, at this hour, in the person's own time.
pub fn at_hour(days: u32, hour: u32) -> i64 {
    let d = js_sys::Date::new_0();
    d.set_date(d.get_date() + days);
    d.set_hours(hour);
    d.set_minutes(0);
    d.set_seconds(0);
    (d.get_time() / 1000.) as i64
}
