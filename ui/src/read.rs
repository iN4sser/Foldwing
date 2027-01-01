//! An open conversation.
use crate::{api::*, list::Labels, parts::*, translate::{self, Speech, Turned}};
use foldwing_shared::{text::*, tint::{Ground, Rgb}, *};
use leptos::prelude::*;
use wasm_bindgen::{JsCast, prelude::*};

/// What can be done with one or several conversations.
#[component]
pub fn Actions() -> impl IntoView {
    let c = ctx();
    let act = move |a: Act| c.act(c.targets(), a);
    let row = move || {
        let id = c.targets_tracked().first().copied();
        c.thread.with(|t| t.as_ref().filter(|t| Some(t.row.id) == id).map(|t| t.row.clone())).or_else(|| c.rows.with(|r| r.iter().find(|r| Some(r.id) == id).cloned())).unwrap_or_default()
    };
    let pinned = Signal::derive(move || row().pinned);
    let away = move || !c.thread.with(|t| t.as_ref().is_none_or(|t| t.inbox)) && c.picked.with(|p| p.is_empty());
    let account = Memo::new(move |_| row().account);
    view! {
        <Show when=away fallback=move || view! { <Tool icon="archive" label=ARCHIVE on=move |_| act(Act::Archive)/> }>
            <Tool icon="inbox" label=TO_INBOX on=move |_| act(Act::Inbox)/>
        </Show>
        <Tool icon="trash" label=DELETE on=move |_| act(Act::Trash)/>
        <Menu icon="clock" label=SNOOZE>
            <Show when=move || row().snoozed.is_some()><button class="choice" on:click=move |_| act(Act::Snooze(0))>{move || c.t(UNSNOOZE)}</button></Show>
            <Times on=move |at| act(Act::Snooze(at))/>
        </Menu>
        <Tool icon="pin" label=PIN lit=pinned on=move |_| act(Act::Pin(!pinned.get_untracked()))/>
        <Menu icon="label" label=LABEL>
            {move || {
                let have = row().labels;
                c.start.with(|s| s.labels.clone()).into_iter().map(|l| {
                    let on = have.contains(&l.id);
                    view! { <button class="choice" on:click=move |_| act(Act::Label(l.id, !on))><i class="dot" data-accent=l.color.clone()></i><span dir="auto">{l.name.clone()}</span>{on.then(|| view! { <Icon name="check"/> })}</button> }
                }).collect_view()
            }}
            <form class="choice" on:click=|e| e.stop_propagation() on:submit=move |e| {
                e.prevent_default();
                let Some(i) = document().get_element_by_id("newlabel").and_then(|i| i.dyn_into::<web_sys::HtmlInputElement>().ok()) else { return };
                let name = i.value().trim().to_string();
                if name.is_empty() { return }
                i.set_value("");
                let targets = c.targets();
                spawn(async move {
                    let color = ACCENTS[c.start.with_untracked(|s| s.labels.len()) % ACCENTS.len()].into();
                    if let Some(id) = c.check(ask::<i64>(Ask::SaveLabel(Label { id: 0, name, color })).await) {
                        c.refresh().await;
                        c.act(targets, Act::Label(id, true));
                    }
                });
            }><input id="newlabel" dir="auto" placeholder=move || c.t(NEW_LABEL)/></form>
        </Menu>
        <Menu icon="folder" label=MOVE_TO>
            {move || tree(&c.start.with(|s| s.folders.iter().filter(|f| f.account == account.get()).cloned().collect::<Vec<_>>())).into_iter().filter_map(|b| b.folder).filter(|f| !matches!(f.role, Role::Sent | Role::Drafts | Role::All)).map(|f| view! {
                <button class="choice" on:click=move |_| act(Act::Move(f.id))><Icon name="folder"/><span dir="auto">{folder_name(c, &f)}</span></button>
            }).collect_view()}
        </Menu>
        <Menu icon="more" label=MORE>
            <button class="choice" on:click=move |_| { let u = row().unread; act(Act::Read(u)); if !u { c.close() } }><Icon name="unread"/>{move || c.t(if row().unread { MARK_READ } else { MARK_UNREAD })}</button>
            <button class="choice" on:click=move |_| act(Act::Junk)><Icon name="junk"/>{move || c.t(IS_JUNK)}</button>
            <button class="choice" on:click=move |_| spawn(async move { c.printing.set(true); wait(60).await; let _ = window().print(); c.printing.set(false) })><Icon name="print"/>{move || c.t(PRINT)}</button>
            <p class="cap">{move || c.t(REMIND)}</p>
            <div class="chips">
                {[0u32, 2, 4, 7].map(|d| view! { <button class="pill" on:click=move |_| act(Act::Follow(d))>{move || if d == 0 { c.t(REMIND_OFF).to_string() } else { c.fill(DAYS, &d.to_string()) }}</button> }).collect_view()}
            </div>
            <p class="cap">{move || c.t(GROUP_AS)}</p>
            <div class="chips">
                {[(Group::People, PEOPLE), (Group::News, NEWS), (Group::Receipts, RECEIPTS), (Group::Notices, NOTICES)].map(|(g, t)| view! {
                    <button class="pill" class:on=move || c.thread.with(|t| t.as_ref().is_some_and(|t| t.group == g)) on:click=move |_| act(Act::Group(g))>{move || c.t(t)}</button>
                }).collect_view()}
            </div>
        </Menu>
    }
}
impl Ctx {
    fn targets_tracked(self) -> Vec<i64> {
        let p = self.picked.get();
        if p.is_empty() { self.open.get().into_iter().collect() } else { p }
    }
}
/// A folder's own name. Only "INBOX" is technical and gets the person's word.
pub fn leaf(c: Ctx, path: &str) -> String {
    if path == "INBOX" { c.t(INBOX).into() } else { path.rsplit(NEST).next().unwrap_or_default().into() }
}
/// The name with the folders above it.
pub fn folder_name(c: Ctx, f: &Folder) -> String {
    f.name.split(NEST).enumerate().map(|(i, n)| if i == 0 { leaf(c, n) } else { n.into() }).collect::<Vec<_>>().join(" / ")
}

#[component]
pub fn Reader() -> impl IntoView {
    let c = ctx();
    let t = move || c.thread.get();
    view! {
        <section class="reader">
            <Show when=move || c.open.get().is_some() fallback=move || view! { <div class="empty big"><Mark/><p>{move || c.t(PICK_ONE)}</p></div> }>
                <div class="bar">
                    <button class="tool narrow" aria-label=move || c.t(BACK) on:click=move |_| c.close()><Icon name="back"/></button>
                    <Show when=move || c.picked.with(|p| p.is_empty())><Actions/></Show>
                </div>
                <div class="scroll" id="reader">
                    {move || t().map(|t| {
                        let last = t.letters.len().saturating_sub(1);
                        let labels = t.row.labels.clone();
                        view! {
                            <h1 class="subject" dir="auto">{if t.row.subject.is_empty() { c.t(NO_SUBJECT).to_string() } else { t.row.subject.clone() }}</h1>
                            <div class="tags">
                                {t.row.waiting.map(|w| view! { <span class="tag"><Icon name="wait"/>{move || c.fill(WAITING_SINCE, &when(w, c.lang.get()))}</span> })}
                                {t.row.snoozed.map(|w| view! { <span class="tag"><Icon name="clock"/>{move || c.fill(SNOOZED_UNTIL, &when_later(w, c.lang.get()))}</span> })}
                                <Labels ids=labels/>
                            </div>
                            {t.letters.iter().enumerate().map(|(i, l)| view! { <One l=l.clone() open=i == last || l.unread/> }).collect_view()}
                            {t.letters.last().cloned().map(|l| view! { <Answer l/> })}
                        }
                    })}
                </div>
            </Show>
        </section>
    }
}
#[component]
fn Answer(l: Letter) -> impl IntoView {
    let c = ctx();
    let many = l.to.len() + l.cc.len() > 1;
    let (a, b, d) = (l.clone(), l.clone(), l);
    view! {
        <div class="answer">
            <button class="primary" on:click=move |_| answer(c, a.clone(), false)><Icon name="reply"/>{move || c.t(REPLY)}</button>
            {many.then(|| view! { <button on:click=move |_| answer(c, b.clone(), true)><Icon name="all"/>{move || c.t(REPLY_ALL)}</button> })}
            <button on:click=move |_| forward(c, d.clone())><Icon name="forward"/>{move || c.t(FORWARD)}</button>
        </div>
    }
}
fn prefixed(subject: &str, with: &str, known: &[&str]) -> String {
    let low = subject.to_lowercase();
    if known.iter().any(|k| low.starts_with(k)) { subject.into() } else { format!("{with} {subject}") }
}
fn safe(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;")
}
pub fn answer(c: Ctx, l: Letter, all: bool) {
    spawn(async move {
        let Some(quote) = c.check(ask::<String>(Ask::Quote(l.id)).await) else { return };
        let me = c.start.with_untracked(|s| s.accounts.iter().find(|a| a.id == l.account).map(|a| a.email.to_lowercase()).unwrap_or_default());
        let mine = |p: &Person| p.email.to_lowercase() == me;
        // Answering one's own email means writing to the same people again.
        let mut to = if l.mine { l.to.clone() } else if l.reply.is_empty() { vec![l.from.clone()] } else { l.reply.clone() };
        let mut cc = vec![];
        if all {
            if !l.mine {
                to.extend(l.to.iter().filter(|p| !mine(p)).cloned());
            }
            cc = l.cc.iter().filter(|p| !mine(p)).cloned().collect();
        }
        let mut had = vec![];
        to.retain(|p| { let e = p.email.to_lowercase(); let new = !had.contains(&e); had.push(e); new });
        cc.retain(|p| !had.contains(&p.email.to_lowercase()));
        let g = c.lang.get_untracked();
        let head = WROTE.get(g).replacen("{}", &safe(l.from.show()), 1).replacen("{}", &full(l.date, g), 1);
        c.compose(Draft {
            account: l.account,
            to,
            cc,
            subject: prefixed(&l.subject, "Re:", &["re:", "رد:", "aw:", "sv:"]),
            html: format!("<div class=\"gmail_quote\"><div dir=\"auto\">{head}</div><blockquote style=\"margin:8px 0 0;padding-inline-start:12px;border-left:2px solid #b8c0cc\">{quote}</blockquote></div>"),
            answers: Some(l.id),
            ..Default::default()
        });
    });
}
pub fn forward(c: Ctx, l: Letter) {
    spawn(async move {
        let Some(quote) = c.check(ask::<String>(Ask::Quote(l.id)).await) else { return };
        let g = c.lang.get_untracked();
        let head = FORWARDED.get(g).replacen("{}", &safe(&format!("{} ({})", l.from.show(), l.from.email)), 1).replacen("{}", &full(l.date, g), 1);
        c.compose(Draft {
            account: l.account,
            subject: prefixed(&l.subject, "Fwd:", &["fwd:", "fw:", "wg:"]),
            html: format!("<div class=\"gmail_quote\"><div dir=\"auto\">{head}</div><br>{quote}</div>"),
            files: l.files.iter().map(|f| Upload { name: f.name.clone(), path: "".into(), size: f.size, file: Some(f.id) }).collect(),
            ..Default::default()
        });
    });
}
/// The address and the reason for the question before a strange link opens.
type Doubt = (String, &'static str);
#[component]
fn One(l: Letter, open: bool) -> impl IntoView {
    let c = ctx();
    let open = RwSignal::new(open);
    let doubt: RwSignal<Option<Doubt>> = RwSignal::new(None);
    let original = RwSignal::new(false);
    let turned: RwSignal<Option<Turned>> = RwSignal::new(translate::known(l.id));
    let l = StoredValue::new(l);
    let who = |v: &[Person]| v.iter().map(|p| p.show().to_string()).collect::<Vec<_>>().join(", ");
    let (from, to, cc, id, trackers, hidden) = l.with_value(|l| (l.from.clone(), who(&l.to), who(&l.cc), l.id, l.trackers, l.hidden));
    let name = from.show().to_string();
    view! {
        <article class="letter-card" class:open=open>
            <header role="button" tabindex="0" on:click=move |_| open.update(|o| *o = !*o) on:keydown=move |e| if e.key() == "Enter" { open.update(|o| *o = !*o) }>
                <Face name=name.clone() of=Some(format!("face/{id}"))/>
                <div class="lines">
                    <div class="top"><b class="who" dir="auto">{name.clone()}</b><Show when=move || open.get()><bdi class="address">{from.email.clone()}</bdi></Show><time>{move || if open.get() { full(l.with_value(|l| l.date), c.lang.get()) } else { when(l.with_value(|l| l.date), c.lang.get()) }}</time></div>
                    <div class="taste" dir="auto">{move || if !open.get() { l.with_value(|l| l.snippet.clone()) } else if to.is_empty() && cc.is_empty() { String::new() } else if to.is_empty() { format!("{} {cc}", c.t(CC)) } else if cc.is_empty() { c.fill(TO_ME, &to) } else { format!("{} · {} {cc}", c.fill(TO_ME, &to), c.t(CC)) }}</div>
                </div>
            </header>
            <Show when=move || open.get()>
                {l.with_value(|l| l.warnings.clone()).into_iter().map(|w| { let (t, v) = match w {
                    Warning::NameLies(a) => (W_NAME, a),
                    Warning::Lookalike(a) => (W_LOOKALIKE, a),
                    Warning::ReplyElsewhere(a) => (W_REPLY, a),
                    Warning::NotProven => (W_PROOF, String::new()),
                }; view! { <p class="note bad"><Icon name="shield"/><span>{move || c.fill(t, &v)}</span></p> } }).collect_view()}
                <Show when=move || { hidden > 0 }>
                    <p class="note"><Icon name="picture"/><span>{move || c.t(PICTURES_HIDDEN)}</span><button on:click=move |_| { c.images.set(true); spawn(c.reread(false)) }>{move || c.t(SHOW_PICTURES)}</button></p>
                </Show>
                {if l.with_value(|l| l.ready) { view! {
                    <div class="views">
                        <Speech l turned/>
                        <Show when=move || l.with_value(|l| l.paper) && c.dark_mail()><button class="quiet" on:click=move |_| original.update(|o| *o = !*o)>{move || c.t(if original.get() { DARK_COLORS } else { ORIGINAL_COLORS })}</button></Show>
                    </div>
                    {move || turned.get().filter(|t| !t.texts[0].is_empty()).map(|t| view! { <p class="turned" dir="auto"><b>{t.texts[0].clone()}</b></p> })}
                    <Paper l doubt original turned/>
                }.into_any() } else { view! { <p class="wait" dir="auto"><i class="spin"></i>{move || c.t(GETTING_TEXT)}</p> }.into_any() }}
                <div class="files">{l.with_value(|l| l.files.clone()).into_iter().map(|f| view! { <File f/> }).collect_view()}</div>
                <div class="foot">
                    <Show when=move || { trackers > 0 }><span class="tag"><Icon name="shield"/>{move || c.fill(TRACKERS, &trackers.to_string())}</span></Show>
                    <Show when=move || l.with_value(|l| l.unsubscribe)>
                        <button class="quiet" on:click=move |_| spawn(async move {
                            match ask::<String>(Ask::Unsubscribe(id)).await {
                                Ok(u) if u.is_empty() => c.say(D_UNSUBSCRIBED),
                                Ok(u) => c.link(u),
                                Err(e) => c.fail(&e),
                            }
                        })>{move || c.t(UNSUBSCRIBE)}</button>
                    </Show>
                </div>
            </Show>
            {move || doubt.get().map(|(url, why)| {
                let u = url.clone();
                view! {
                    <Dialog title=Signal::derive(move || c.t(LINK_TITLE).into()) close=move |_| doubt.set(None)>
                        <p>{move || c.t(match why { "number" => LINK_NUMBER, "disguise" => LINK_DISGUISE, _ => LINK_OTHER })}</p>
                        <bdi class="url" dir="ltr">{url}</bdi>
                        <div class="buttons"><button class="primary" on:click=move |_| doubt.set(None)>{move || c.t(CANCEL)}</button><button on:click=move |_| { c.link(u.clone()); doubt.set(None) }>{move || c.t(OPEN_ANYWAY)}</button></div>
                    </Dialog>
                }
            })}
        </article>
    }
}
const PAPER: &str = ":host{display:block;contain:content;overflow:auto hidden}.letter{font:400 15px/1.6 Readex,system-ui,sans-serif;overflow-wrap:anywhere;color:inherit;min-width:0}.letter img{max-width:100%;height:auto}.letter a{color:var(--link)}.letter table{max-width:100%}.letter pre{white-space:pre-wrap}.letter p:first-child{margin-top:0}.folded>.gmail_quote,.folded blockquote,.folded .moz-cite-prefix,.folded .yahoo_quoted{display:none!important}.letter blockquote{margin:8px 0;padding-inline-start:12px;border-inline-start:2px solid color-mix(in srgb,currentColor 25%,transparent)}";
/// The email itself, in a room of its own: its styles cannot get out, and scripts were removed before.
#[component]
fn Paper(l: StoredValue<Letter>, doubt: RwSignal<Option<Doubt>>, original: RwSignal<bool>, turned: RwSignal<Option<Turned>>) -> impl IntoView {
    let c = ctx();
    let place = NodeRef::<leptos::html::Div>::new();
    let quoted = l.with_value(|l| l.html.contains("gmail_quote") || l.html.contains("<blockquote") || l.html.contains("yahoo_quoted"));
    let folded = RwSignal::new(quoted);
    let body: StoredValue<Option<web_sys::Element>, LocalStorage> = StoredValue::new_local(None);
    Effect::new(move |_| {
        let Some(el) = place.get() else { return };
        if el.shadow_root().is_some() {
            return;
        }
        let Ok(root) = el.attach_shadow(&web_sys::ShadowRootInit::new(web_sys::ShadowRootMode::Open)) else { return };
        let make = |tag: &str| document().create_element(tag).expect("an element");
        let (own, theirs, div) = (make("style"), make("style"), make("div"));
        own.set_text_content(Some(PAPER));
        l.with_value(|l| {
            // Their style sheet first, ours has the last word.
            theirs.set_text_content(Some(&l.css));
        });
        div.set_class_name("letter");
        let _ = div.set_attribute("dir", "auto");
        for n in [&theirs, &own, &div] {
            let _ = root.append_child(n);
        }
        let click = Closure::<dyn FnMut(web_sys::MouseEvent)>::new(move |e: web_sys::MouseEvent| {
            let Some(a) = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).and_then(|t| t.closest("a[href]").ok().flatten()) else { return };
            e.prevent_default();
            let url = a.get_attribute("href").unwrap_or_default();
            match a.get_attribute("data-warn").as_deref() {
                Some("number") => doubt.set(Some((url, "number"))),
                Some("disguise") => doubt.set(Some((url, "disguise"))),
                Some(_) => doubt.set(Some((url, "other"))),
                None => c.link(url),
            }
        });
        for kind in ["click", "auxclick"] {
            let _ = root.add_event_listener_with_callback(kind, click.as_ref().unchecked_ref());
        }
        click.forget();
        // A picture is as large as it says only when it is here.
        let seen = Closure::<dyn FnMut(web_sys::Event)>::new(move |e: web_sys::Event| {
            if let Some(i) = e.target().and_then(|t| t.dyn_into::<web_sys::HtmlImageElement>().ok()) {
                back(&i);
            }
        });
        let _ = root.add_event_listener_with_callback_and_bool("load", seen.as_ref().unchecked_ref(), true);
        seen.forget();
        body.set_value(Some(div));
    });
    Effect::new(move |_| {
        let dark = l.with_value(|l| l.paper) && !original.get() && c.dark_mail();
        let Some(el) = place.get() else { return };
        body.with_value(|b| {
            let Some(b) = b else { return };
            l.with_value(|l| b.set_inner_html(&l.html));
            let _ = b.set_attribute("dir", "auto");
            let _ = el.class_list().toggle_with_force("white", l.with_value(|l| l.paper));
            turned.with(|t| if let Some(t) = t { t.put(b) });
            if dark {
                darken(b);
                let _ = el.class_list().remove_1("white");
            }
        });
    });
    Effect::new(move |_| {
        let f = folded.get();
        place.track();
        body.with_value(|b| {
            if let Some(b) = b {
                let _ = b.class_list().toggle_with_force("folded", f);
            }
        });
    });
    view! {
        <div class="paper" node_ref=place></div>
        <Show when=move || quoted && folded.get()><button class="quoted" title=move || c.t(QUOTED) aria-label=move || c.t(QUOTED) on:click=move |_| folded.set(false)><Icon name="more"/></button></Show>
    }
}
/// Gives an email dark colors. All of them are read first, because children inherit what is changed on the way.
fn darken(letter: &web_sys::Element) {
    let style = |e: &web_sys::Element| window().get_computed_style(e).ok().flatten();
    let Some(paper) = document().document_element().and_then(|e| style(&e)).and_then(|s| s.get_property_value("--paper").ok()).and_then(|v| Rgb::read(&v)).map(|c| c.0) else { return };
    let mut next = vec![(letter.clone(), Ground::new(paper))];
    let mut change = vec![];
    while let Some((e, around)) = next.pop() {
        let Some(s) = style(&e) else { continue };
        let get = |n: &str| s.get_property_value(n).unwrap_or_default();
        let color = |n: &str| Rgb::read(&get(n)).filter(|c| c.1 > 0.);
        let mut new: Vec<(&str, String)> = vec![];
        let mut ground = around;
        if let Some((c, a)) = color("background-color") {
            ground = around.under(c, a, paper);
            new.push(("background-color", if ground == around { "transparent".into() } else { ground.new.css() }));
        }
        let image = get("background-image");
        // Some senders give only a gradient. Its first color stands for it, or white text on it would seem hidden.
        if let Some((c, a)) = image.find("rgb").and_then(|i| image[i..].split_inclusive(')').next()).and_then(Rgb::read) {
            ground = around.under(c, a, paper);
            new.retain(|n| n.0 != "background-color");
            new.push(("background-color", ground.new.css()));
        }
        if image != "none" {
            new.push(("background-image", "none".into()));
        }
        if let Some((c, _)) = color("color") {
            new.push(("color", ground.text(c).css()));
        }
        for (side, width) in [("border-top-color", "border-top-width"), ("border-right-color", "border-right-width"), ("border-bottom-color", "border-bottom-width"), ("border-left-color", "border-left-width")] {
            if get(width) != "0px"
                && let Some((c, _)) = color(side)
            {
                new.push((side, around.line(c, paper).css()));
            }
        }
        let inside = e.children();
        next.extend((0..inside.length()).filter_map(|i| inside.item(i)).map(|c| (c, ground)));
        change.push((e, new, ground.old));
    }
    for (e, new, old) in change {
        if let Some(i) = e.dyn_ref::<web_sys::HtmlImageElement>() {
            let _ = i.set_attribute("data-ground", &old.css());
            back(i);
        }
        if let Some(h) = e.dyn_ref::<web_sys::HtmlElement>() {
            for (n, v) in new {
                let _ = h.style().set_property_with_priority(n, &v, "important");
            }
        }
    }
}
/// A logo with see-through parts was drawn for the ground it had, so it keeps that. Spacers are left out.
fn back(i: &web_sys::HtmlImageElement) {
    if let Some(c) = i.get_attribute("data-ground").filter(|_| i.natural_width() > 8 && i.natural_height() > 8) {
        let _ = web_sys::HtmlElement::style(i).set_property_with_priority("background-color", &c, "important");
    }
}
pub fn file_icon(name: &str, mime: &str) -> &'static str {
    let end = name.rsplit('.').next().unwrap_or("").to_lowercase();
    match end.as_str() {
        _ if mime.starts_with("image/") => "picture",
        "xls" | "xlsx" | "csv" | "ods" => "sheet",
        _ => "file",
    }
}
/// Files that run something when they are opened.
fn risky(name: &str) -> bool {
    let end = name.rsplit('.').next().unwrap_or("").to_lowercase();
    ["exe", "msi", "bat", "cmd", "com", "scr", "ps1", "vbs", "vbe", "js", "jse", "wsf", "hta", "jar", "lnk", "url", "reg", "iso", "img", "vhd", "dll", "cpl", "msix", "appx", "app", "dmg", "pkg", "command", "sh", "run", "deb", "rpm", "appimage", "desktop", "xlsm", "docm", "pptm", "html", "htm", "svg", "one"].contains(&end.as_str())
}
#[component]
pub fn File(f: FileInfo) -> impl IntoView {
    let c = ctx();
    let (id, name) = (f.id, f.name.clone());
    let ask_first = RwSignal::new(false);
    let look = RwSignal::new(false);
    let picture = f.mime.starts_with("image/") && !f.mime.contains("svg");
    let open = move || spawn(async move { c.check(call::<()>("open_file", serde_json::json!({ "file": id })).await); });
    let danger = risky(&name);
    let (n, alt) = (name.clone(), name.clone());
    let start = move |_| if picture { look.set(true) } else if danger { ask_first.set(true) } else { open() };
    let src = move || format!("{}file/{id}", pictures());
    view! {
        <div class="file">
            <button class="main" on:click=start title=move || c.t(OPEN)>
                {if picture { view! { <img src=src alt="" loading="lazy"/> }.into_any() } else { view! { <Icon name=file_icon(&f.name, &f.mime)/> }.into_any() }}
                <span class="lines"><bdi class="name">{name}</bdi><small>{size(f.size)}</small></span>
            </button>
            <button class="tool" title=move || c.t(SAVE_AS) aria-label=move || c.t(SAVE_AS) on:click=move |_| { let n = n.clone(); spawn(async move {
                if let Some(true) = c.check(call::<bool>("save_file", serde_json::json!({ "file": id, "name": n })).await) { c.say(D_SAVED) }
            }) }><Icon name="down"/></button>
        </div>
        <Show when=move || look.get()>
            <div class="shade look" on:click=move |_| look.set(false)><img src=src alt=alt.clone()/><button class="tool" aria-label=move || c.t(CLOSE)><Icon name="x"/></button></div>
        </Show>
        <Show when=move || ask_first.get()>
            <Dialog title=Signal::derive(move || c.t(OPEN).into()) close=move |_| ask_first.set(false)>
                <p>{move || c.t(RISKY_FILE)}</p>
                <div class="buttons"><button class="primary" on:click=move |_| ask_first.set(false)>{move || c.t(CANCEL)}</button><button on:click=move |_| { ask_first.set(false); open() }>{move || c.t(OPEN_ANYWAY)}</button></div>
            </Dialog>
        </Show>
    }
}
