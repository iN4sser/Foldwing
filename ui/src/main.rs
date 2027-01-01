//! The interface. It runs in the app's window and asks the engine for everything.
mod api;
mod files;
mod list;
mod parts;
mod read;
mod settings;
mod setup;
mod translate;
mod write;

use api::*;
use foldwing_shared::{text::*, *};
use leptos::prelude::*;
use parts::*;
use wasm_bindgen::{JsCast, prelude::Closure};

fn main() {
    console_error_panic_hook::set_once();
    mount_to_body(Root);
}
pub async fn look_for_update(c: Ctx, tell: bool) {
    match call::<Option<Release>>("look_for_update", serde_json::json!({})).await {
        Ok(None) if tell => c.say(NO_UPDATE),
        Err(e) if tell => c.fail(&e),
        Ok(Some(r)) => {
            // Fetched without a question. It starts with the next start, or with the button.
            if r.automatic && c.settings_now().updates {
                let done = call::<()>("fetch_update", serde_json::json!({})).await;
                c.progress.set(None);
                if let Err(e) = done {
                    if tell {
                        c.fail(&e);
                    }
                    return;
                }
            }
            c.release.set(Some(r));
        }
        _ => {}
    }
}
/// Foldwing can stay open for weeks, so it keeps looking, and updates while nobody is using it.
async fn keep_up(c: Ctx) {
    let mut minutes = 0u32;
    loop {
        wait(600_000).await;
        minutes += 10;
        if !c.settings_now().updates {
            continue;
        }
        if c.release.with_untracked(|r| r.as_ref().is_some_and(|r| r.automatic)) && c.draft.with_untracked(|d| d.is_none()) {
            let _ = call::<()>("install_update", serde_json::json!({ "quiet": true })).await;
        }
        if minutes >= 180 {
            minutes = 0;
            look_for_update(c, false).await;
        }
    }
}

#[component]
fn Root() -> impl IntoView {
    let start = RwSignal::new(Start::default());
    let c = Ctx {
        start,
        lang: Memo::new(move |_| start.with(|s| Lang::choose(&s.settings.lang, &s.locale))),
        page: RwSignal::new(Page::Mail),
        query: RwSignal::new(Query { group: Some(Group::People), ..Default::default() }),
        rows: RwSignal::default(),
        loaded: RwSignal::default(),
        more: RwSignal::default(),
        counts: RwSignal::default(),
        open: RwSignal::default(),
        thread: RwSignal::default(),
        images: RwSignal::default(),
        picked: RwSignal::default(),
        draft: RwSignal::default(),
        toast: RwSignal::default(),
        adding: RwSignal::default(),
        keys: RwSignal::default(),
        side: RwSignal::default(),
        fly: RwSignal::default(),
        drops: RwSignal::default(),
        release: RwSignal::default(),
        progress: RwSignal::default(),
        changed: RwSignal::default(),
        night: RwSignal::default(),
        printing: RwSignal::default(),
        learning: RwSignal::default(),
    };
    provide_context(c);
    let ready = RwSignal::new(false);
    let pending = RwSignal::new(false);
    listen("engine", move |e: Event| match e {
        // Many at once while mail is coming in, so they are gathered for a moment.
        Event::Changed => {
            if !pending.get_untracked() {
                pending.set(true);
                spawn(async move {
                    wait(300).await;
                    pending.set(false);
                    c.refresh().await;
                    c.changed.update(|n| *n += 1);
                    c.reread(false).await;
                });
            }
        }
        Event::Status(s) => c.start.update(|a| match a.statuses.iter_mut().find(|o| o.account == s.account) {
            Some(o) => *o = s,
            None => a.statuses.push(s),
        }),
        Event::NotSent(_, code) => {
            let l = c.lang.get_untracked();
            c.show(Toast { bad: true, text: format!("{}. {}", NOT_SENT.get(l), error(&code, l)), back: None }, 12000);
        }
        Event::Learning(p) => c.learning.set(Some(p)),
        Event::Progress(p) => c.progress.set((p < 1.).then_some(p)),
        Event::Sent(_) | Event::Notify(_) => {}
    });
    // A click on a notification.
    listen("show", move |t: i64| {
        c.visit(|q| *q = Query { place: Place::Inbox, ..Default::default() });
        c.read(t);
    });
    // An address from a website's mail link.
    listen("mailto", move |d: Draft| c.compose(d));
    listen("dropped", move |f: Vec<Upload>| {
        if c.draft.with_untracked(|d| d.is_none()) {
            c.compose(Draft::default());
        }
        c.drops.set(f);
    });
    spawn(async move {
        if let Some(s) = c.check(ask::<Start>(Ask::Start).await) {
            let updates = s.settings.updates;
            if !s.settings.focus {
                c.query.update(|q| q.group = None);
            }
            c.start.set(s);
            ready.set(true);
            list::watch(c);
            let _ = call::<()>("ready", serde_json::json!({})).await;
            if updates {
                look_for_update(c, false).await;
            }
            keep_up(c).await;
        }
    });
    Effect::new(move |_| {
        let (l, s) = (c.lang.get(), c.settings());
        if let Some(e) = document().document_element() {
            for (k, v) in [("lang", l.code()), ("dir", if l == Lang::Ar { "rtl" } else { "ltr" }), ("data-theme", &s.theme), ("data-accent", &s.accent)] {
                let _ = e.set_attribute(k, v);
            }
        }
    });
    Effect::new(move |_| {
        if c.fly.get() {
            spawn(async move {
                wait(1300).await;
                c.fly.set(false);
            });
        }
    });
    if let Ok(Some(m)) = window().match_media("(prefers-color-scheme:dark)") {
        c.night.set(m.matches());
        let n = m.clone();
        let turn = Closure::<dyn FnMut()>::new(move || c.night.set(n.matches()));
        m.set_onchange(Some(turn.as_ref().unchecked_ref()));
        turn.forget();
    }
    // On paper an email has its own colors.
    for (name, on) in [("beforeprint", true), ("afterprint", false)] {
        let _ = window_event_listener_untyped(name, move |_| c.printing.set(on));
    }
    let keys = window_event_listener(leptos::ev::keydown, move |e| press(c, &e));
    on_cleanup(move || keys.remove());
    let empty = Memo::new(move |_| c.start.with(|s| s.accounts.is_empty()));
    view! {
        <Show when=move || ready.get() && empty.get()><main class="welcome"><setup::Setup first=true done=move |_| ()/></main></Show>
        <Show when=move || ready.get() && !empty.get()>
            <div class="app" class:reading=move || c.open.get().is_some() class:menu-open=move || c.side.get()>
                <Side/>
                <div class="veil side-veil" on:click=move |_| c.side.set(false)></div>
                {move || match c.page.get() {
                    Page::Mail => view! { <list::List/><read::Reader/> }.into_any(),
                    Page::Files => view! { <files::Files/> }.into_any(),
                    Page::Drafts => view! { <write::Waiting outbox=false/> }.into_any(),
                    Page::Outbox => view! { <write::Waiting outbox=true/> }.into_any(),
                    Page::Settings => view! { <settings::Settings/> }.into_any(),
                }}
            </div>
        </Show>
        {move || c.draft.get().map(|draft| view! { <write::Composer draft/> })}
        <Show when=move || c.adding.get()><Dialog title=Signal::derive(move || c.t(ADD_ACCOUNT).into()) close=move |_| c.adding.set(false)><setup::Setup done=move |_| c.adding.set(false)/></Dialog></Show>
        <Show when=move || c.keys.get()><Keys/></Show>
        <Show when=move || c.fly.get()><div class="fly" aria-hidden="true"><Mark/></div></Show>
        <div class="toasts" role="status">{move || c.toast.get().map(|t| view! {
            <div class="toast" class:bad=t.bad><span>{t.text}</span>
                {t.back.map(|b| view! { <button on:click=move |_| { c.toast.set(None); match b.clone() { Back::Act(v, a) => c.act(v, a), Back::Unsend(id) => write::unsend(c, id) } }>{move || c.t(UNDO)}</button> })}
                <button class="tool" aria-label=move || c.t(CLOSE) on:click=move |_| c.toast.set(None)><Icon name="x"/></button></div>
        })}</div>
    }
}
const KEYS: &[(&str, Tx)] = &[("J  K", K_MOVE), ("E", ARCHIVE), ("#", DELETE), ("S", PIN), ("U", MARK_UNREAD), ("R", REPLY), ("A", REPLY_ALL), ("F", FORWARD), ("C", NEW), ("/", SEARCH), ("Ctrl Enter", SEND), ("Esc", CLOSE), ("?", SHORTCUTS)];
#[component]
fn Keys() -> impl IntoView {
    let c = ctx();
    view! { <Dialog title=Signal::derive(move || c.t(SHORTCUTS).into()) close=move |_| c.keys.set(false)><dl class="keys">{KEYS.iter().map(|(k, t)| view! { <div><dt dir="ltr">{k.split(' ').filter(|k| !k.is_empty()).map(|k| view! { <kbd>{k.to_string()}</kbd> }).collect_view()}</dt><dd>{move || c.t(*t)}</dd></div> }).collect_view()}</dl></Dialog> }
}
fn press(c: Ctx, e: &web_sys::KeyboardEvent) {
    let typing = e.target().and_then(|t| t.dyn_into::<web_sys::HtmlElement>().ok()).is_some_and(|t| matches!(t.tag_name().as_str(), "INPUT" | "TEXTAREA" | "SELECT") || t.is_content_editable());
    let over = c.draft.with_untracked(|d| d.is_some()) || c.adding.get_untracked() || c.keys.get_untracked();
    if e.key() == "Escape" && !over {
        if c.picked.with_untracked(|p| p.is_empty()) { c.close() } else { c.picked.set(vec![]) }
        return;
    }
    if typing || over || e.ctrl_key() || e.meta_key() || e.alt_key() || c.start.with_untracked(|s| s.accounts.is_empty()) {
        if c.keys.get_untracked() && e.key() == "Escape" {
            c.keys.set(false);
        }
        return;
    }
    let last = || c.thread.with_untracked(|t| t.as_ref().and_then(|t| t.letters.last().cloned()));
    let step = |d: i32| {
        let next = c.rows.with_untracked(|r| match c.open.get_untracked().and_then(|o| r.iter().position(|r| r.id == o)) {
            Some(i) => r.get((i as i32 + d).max(0) as usize).map(|r| r.id),
            None => r.first().map(|r| r.id),
        });
        if let Some(n) = next {
            c.read(n);
            if let Some(el) = document().get_element_by_id(&format!("row{n}")) {
                let o = web_sys::ScrollIntoViewOptions::new();
                o.set_block(web_sys::ScrollLogicalPosition::Nearest);
                el.scroll_into_view_with_scroll_into_view_options(&o);
            }
        }
    };
    // By the place of the key, so that they also work with an Arabic keyboard.
    match (e.code().as_str(), e.shift_key()) {
        ("KeyJ", _) | ("ArrowDown", _) => step(1),
        ("KeyK", _) | ("ArrowUp", _) => step(-1),
        ("KeyE", _) => c.act(c.targets(), Act::Archive),
        ("Digit3", true) | ("Delete", _) => c.act(c.targets(), Act::Trash),
        ("KeyS", _) => { let on = c.thread.with_untracked(|t| t.as_ref().is_some_and(|t| t.row.pinned)); c.act(c.targets(), Act::Pin(!on)) }
        ("KeyU", _) => { c.act(c.targets(), Act::Read(false)); c.close() }
        ("KeyR", _) => if let Some(l) = last() { read::answer(c, l, false) },
        ("KeyA", _) => if let Some(l) = last() { read::answer(c, l, true) },
        ("KeyF", _) => if let Some(l) = last() { read::forward(c, l) },
        ("KeyC", _) => c.compose(Draft::default()),
        _ if e.key() == "?" || e.key() == "؟" => c.keys.set(true),
        _ if e.code() == "Slash" || e.key() == "/" => if let Some(s) = document().get_element_by_id("search").and_then(|s| s.dyn_into::<web_sys::HtmlElement>().ok()) { let _ = s.focus(); },
        _ => return,
    }
    e.prevent_default();
}

#[component]
fn Side() -> impl IntoView {
    let c = ctx();
    let at = move |p: &Place| c.page.get() == Page::Mail && c.query.with(|q| q.place == *p && q.text.trim().is_empty());
    let visit = move |p: Place| c.visit(move |q| { q.group = (p == Place::Inbox).then_some(Group::People); q.place = p; q.text.clear(); q.unread = false });
    let place = move |p: Place, icon: &'static str, n: fn(&Counts) -> u32| {
        let (a, b, d) = (p.clone(), p.clone(), p.clone());
        view! { <button class="nav" class:on=move || at(&a) on:click=move |_| visit(b.clone())><Icon name=icon/><span>{move || list::title(c, &d)}</span>{move || { let n = c.counts.with(n); (n > 0).then(|| view! { <em>{n}</em> }) }}</button> }
    };
    let page = move |p: Page, icon: &'static str, t: Tx, n: fn(&Counts) -> u32| view! { <button class="nav" class:on=move || c.page.get() == p on:click=move |_| c.go(p)><Icon name=icon/><span>{move || c.t(t)}</span>{move || { let n = c.counts.with(n); (n > 0).then(|| view! { <em>{n}</em> }) }}</button> };
    let folders = RwSignal::new(false);
    let own = Memo::new(move |_| { let q = c.query.get(); c.start.with(|s| s.folders.iter().filter(|f| f.role == Role::Normal && q.account.is_none_or(|a| a == f.account) && q.profile.is_none_or(|p| s.accounts.iter().any(|a| a.id == f.account && a.profile == p))).cloned().collect::<Vec<_>>()) });
    let mailbox = move || c.query.with(|q| q.account.map(|a| format!("a{a}")).or(q.profile.map(|p| format!("p{p}"))).unwrap_or_default());
    let state = move || c.start.with(|s| {
        let l = c.lang.get();
        let left: u32 = s.statuses.iter().map(|s| s.left).sum();
        let bad = s.statuses.iter().find(|s| !s.error.is_empty()).map(|s| s.error.clone());
        match bad {
            Some(e) => (true, error(&e, l).to_string()),
            None if left > 0 => (false, LOADING_MAIL.get(l).replace("{}", &left.to_string())),
            None if s.statuses.iter().any(|s| s.busy) => (false, CHECKING.get(l).into()),
            None => (false, String::new()),
        }
    });
    let busy = move || c.start.with(|s| s.statuses.iter().any(|s| s.busy));
    view! {
        <nav class="side">
            <div class="brand"><Mark/><b>"Foldwing"</b></div>
            <button class="primary new" on:click=move |_| c.compose(Draft::default())><Icon name="draft"/>{move || c.t(NEW)}</button>
            <label class="mailbox"><select aria-label=move || c.t(PROFILE) prop:value=mailbox on:change=move |e| {
                let v = value(&e);
                let id = v.get(1..).and_then(|n| n.parse().ok());
                c.visit(|q| { q.account = id.filter(|_| v.starts_with('a')); q.profile = id.filter(|_| v.starts_with('p')); if !matches!(q.place, Place::Inbox | Place::Pinned | Place::Snoozed | Place::Sent | Place::Archive | Place::Junk | Place::Trash) { q.place = Place::Inbox } });
            }>
                <option value="" selected=move || mailbox().is_empty()>{move || c.t(ALL)}</option>
                {move || c.start.with(|s| (s.profiles.clone(), s.accounts.clone())).pipe(|(p, a)| p.into_iter().filter(|p| a.iter().any(|a| a.profile == p.id)).map(|p| {
                    let v = format!("p{}", p.id);
                    let w = v.clone();
                    let inside = a.iter().filter(|a| a.profile == p.id).map(|a| { let v = format!("a{}", a.id); let w = v.clone(); view! { <option value=v selected=move || mailbox() == w>{format!("\u{a0}\u{a0}{}", a.email)}</option> } }).collect_view();
                    view! { <option value=v selected=move || mailbox() == w>{c.profile_name(&p)}</option>{inside} }
                }).collect_view())}
            </select>
                <span class="mine">{move || { let q = c.query.with(|q| (q.account, q.profile)); c.start.with(|s| s.accounts.iter().filter(|a| q.0.is_none_or(|i| i == a.id) && q.1.is_none_or(|p| p == a.profile)).take(3).map(|a| view! { <Face name=a.email.clone() of=Some(format!("own/{}", a.id))/> }).collect_view()) }}</span>
            </label>
            <div class="places">
                {place(Place::Inbox, "inbox", |c| c.groups.iter().sum())}
                {place(Place::Pinned, "pin", |_| 0)}
                {place(Place::Snoozed, "clock", |c| c.snoozed)}
                {place(Place::FollowUp, "wait", |c| c.follow)}
                {page(Page::Drafts, "draft", DRAFTS, |c| c.drafts)}
                <Show when=move || c.counts.with(|c| c.outbox > 0) || c.page.get() == Page::Outbox>{page(Page::Outbox, "out", OUTBOX, |c| c.outbox)}</Show>
                {place(Place::Sent, "sent", |_| 0)}
                {page(Page::Files, "clip", FILES, |_| 0)}
                {place(Place::Archive, "archive", |_| 0)}
                {place(Place::Junk, "junk", |_| 0)}
                {place(Place::Trash, "trash", |_| 0)}
                <Show when=move || c.start.with(|s| !s.labels.is_empty())>
                    <p class="cap">{move || c.t(LABELS)}</p>
                    {move || c.start.with(|s| s.labels.clone()).into_iter().map(|l| { let p = Place::Label(l.id); view! { <button class="nav" class:on=move || at(&p) on:click=move |_| visit(Place::Label(l.id))><i class="dot" data-accent=l.color.clone()></i><span dir="auto">{l.name.clone()}</span></button> } }).collect_view()}
                </Show>
                <Show when=move || own.with(|f| !f.is_empty())>
                    <button class="cap" aria-expanded=move || folders.get().to_string() on:click=move |_| folders.update(|f| *f = !*f)>{move || c.t(FOLDERS)}<Icon name="down"/></button>
                    <Show when=move || folders.get()>{move || own.get().into_iter().map(|f| { let p = Place::Folder(f.id); view! { <button class="nav" class:on=move || at(&p) on:click=move |_| visit(Place::Folder(f.id))><Icon name="folder"/><span dir="auto">{f.name.clone()}</span>{(f.unread > 0).then(|| view! { <em>{f.unread}</em> })}</button> } }).collect_view()}</Show>
                </Show>
            </div>
            <Show when=move || c.release.get().is_some()>
                <div class="newer"><b>{move || c.fill(NEW_VERSION, &c.release.get().map(|r| r.version).unwrap_or_default())}</b>
                    <button class="primary" disabled=move || c.progress.get().is_some() on:click=move |_| if c.release.get_untracked().is_some_and(|r| r.automatic) { spawn(async move { c.progress.set(Some(0.)); c.check(call::<()>("install_update", serde_json::json!({ "quiet": false })).await); c.progress.set(None) }) } else { c.link(format!("{REPO}/releases/latest")) }>
                        {move || match c.progress.get() { Some(p) => format!("{:.0}%", p * 100.), None => c.t(if c.release.get().is_some_and(|r| r.automatic) { UPDATE_NOW } else { OPEN_PAGE }).into() }}</button></div>
            </Show>
            <Show when=move || !state().1.is_empty()><p class="state" class:bad=move || state().0>{move || state().1}</p></Show>
            <div class="end"><button class="nav" class:on=move || c.page.get() == Page::Settings on:click=move |_| c.go(Page::Settings)><Icon name="gear"/><span>{move || c.t(SETTINGS)}</span></button>
                <button class="tool" class:turning=busy title=move || c.t(CHECK_NOW) aria-label=move || c.t(CHECK_NOW) on:click=move |_| spawn(async move { let _ = ask::<()>(Ask::SyncNow).await; })><Icon name="sync"/></button></div>
        </nav>
    }
}
trait Pipe: Sized {
    fn pipe<R>(self, f: impl FnOnce(Self) -> R) -> R {
        f(self)
    }
}
impl<T> Pipe for T {}
