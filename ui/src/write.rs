//! Writing an email.
use crate::{api::*, parts::*};
use foldwing_shared::{text::*, *};
use leptos::prelude::*;
use wasm_bindgen::{JsCast, prelude::*};

fn command(name: &str, value: &str) {
    if let Ok(d) = document().dyn_into::<web_sys::HtmlDocument>() {
        let _ = d.exec_command_with_show_ui_and_value(name, false, value);
    }
}
/// A place to write with formatting. `html` follows what is written. A change of `load` puts new text in.
#[component]
pub fn Rich(html: RwSignal<String>, load: RwSignal<u32>, hint: Tx, #[prop(optional)] focus: bool) -> impl IntoView {
    let c = ctx();
    let place = NodeRef::<leptos::html::Div>::new();
    Effect::new(move |_| {
        load.track();
        let Some(el) = place.get() else { return };
        // Only text that went through the engine's cleaning, or the person's own, gets here.
        el.set_inner_html(&html.get_untracked());
        if focus {
            let _ = el.focus();
            if let Ok(Some(s)) = window().get_selection() {
                let _ = s.collapse_with_offset(Some(&el), 0);
            }
        }
    });
    let read = move || {
        if let Some(el) = place.get_untracked() {
            html.set(el.inner_html());
        }
    };
    // A click on the empty paper starts above the signature, not behind it.
    let blank = move |e: web_sys::MouseEvent| {
        let Some(el) = place.get_untracked() else { return };
        let on_paper = e.target().and_then(|t| t.dyn_into::<web_sys::Element>().ok()).is_some_and(|t| t.class_name() == "rich");
        let Some(first) = el.first_element_child().filter(|f| on_paper && f.text_content().unwrap_or_default().trim().is_empty()) else { return };
        if let Ok(Some(s)) = window().get_selection() && s.is_collapsed() {
            let _ = s.collapse_with_offset(Some(&first), 0);
        }
    };
    // Pictures from the clipboard go into the text.
    let paste = move |e: leptos::ev::ClipboardEvent| {
        let Some(list) = e.clipboard_data().map(|d| d.items()) else { return };
        for i in 0..list.length() {
            let Some(f) = list.get(i).filter(|i| i.type_().starts_with("image/")).and_then(|i| i.get_as_file().ok().flatten()) else { continue };
            e.prevent_default();
            let Ok(r) = web_sys::FileReader::new() else { return };
            let r2 = r.clone();
            let done = Closure::once_into_js(move || {
                if let Some(data) = r2.result().ok().and_then(|v| v.as_string()) {
                    command("insertImage", &data);
                }
            });
            r.set_onload(Some(done.unchecked_ref()));
            let _ = r.read_as_data_url(&f);
            return;
        }
    };
    view! { <div class="rich" contenteditable="true" dir="auto" role="textbox" aria-multiline="true" aria-label=move || c.t(hint) data-hint=move || c.t(hint) node_ref=place on:input=move |_| read() on:blur=move |_| read() on:paste=paste on:mouseup=blank></div> }
}
#[component]
pub fn Format() -> impl IntoView {
    let c = ctx();
    let link: RwSignal<Option<web_sys::Range>, LocalStorage> = RwSignal::new_local(None);
    let tool = |icon, label, cmd: &'static str, v: &'static str| view! { <Tool icon label on=move |_| command(cmd, v)/> };
    let address = RwSignal::new(String::new());
    view! {
        <div class="format">
            {tool("bold", BOLD, "bold", "")}
            {tool("italic", ITALIC, "italic", "")}
            {tool("under", UNDERLINE, "underline", "")}
            {tool("list", LIST, "insertUnorderedList", "")}
            {tool("numbers", NUMBERS, "insertOrderedList", "")}
            {tool("quote", QUOTE, "formatBlock", "blockquote")}
            <Tool icon="link" label=LINK on=move |_| {
                // The selection is lost as soon as the address is typed.
                link.set(window().get_selection().ok().flatten().and_then(|s| s.get_range_at(0).ok()));
            }/>
            {tool("clear", CLEAR, "removeFormat", "")}
            <Show when=move || link.with(|l| l.is_some())>
                <Dialog title=Signal::derive(move || c.t(LINK).into()) close=move |_| link.set(None)>
                    <form on:submit=move |e| {
                        e.prevent_default();
                        let a = address.get_untracked().trim().to_string();
                        let a = if a.contains("://") || a.starts_with("mailto:") { a } else { format!("https://{a}") };
                        if let (Some(r), Ok(Some(s))) = (link.get_untracked(), window().get_selection()) {
                            let _ = s.remove_all_ranges();
                            let _ = s.add_range(&r);
                            if r.collapsed() {
                                command("insertHTML", &format!("<a href=\"{0}\">{0}</a>", a.replace('"', "").replace('<', "")));
                            } else {
                                command("createLink", &a);
                            }
                        }
                        address.set(String::new());
                        link.set(None);
                    }>
                        <label class="field"><span>{move || c.t(LINK_ADDRESS)}</span><input dir="ltr" autofocus prop:value=address on:input=move |e| address.set(value(&e))/></label>
                        <div class="buttons"><button class="primary">{move || c.t(ADD)}</button></div>
                    </form>
                </Dialog>
            </Show>
        </div>
    }
}

/// The receivers of one line, with suggestions while typing.
#[component]
fn Receivers(label: Tx, list: RwSignal<Vec<Person>>, #[prop(optional)] focus: bool, children: Children) -> impl IntoView {
    let c = ctx();
    let typed = RwSignal::new(String::new());
    let found: RwSignal<Vec<Person>> = RwSignal::default();
    let at = RwSignal::new(0usize);
    let input = NodeRef::<leptos::html::Input>::new();
    let add = move |p: Person| {
        list.update(|l| if !l.iter().any(|o| o.email.eq_ignore_ascii_case(&p.email)) { l.push(p) });
        typed.set(String::new());
        found.set(vec![]);
    };
    // Also takes "Name <address>" and several addresses at once.
    let take = move || {
        let t = typed.get_untracked();
        let mut rest = vec![];
        for part in t.split([',', ';', '\n']).map(|p| p.trim()).filter(|p| !p.is_empty()) {
            let (name, email) = match part.split_once('<') {
                Some((n, e)) => (n.trim().trim_matches('"').to_string(), e.trim_end_matches('>').trim().to_string()),
                None => (String::new(), part.to_string()),
            };
            if email.contains('@') { add(Person { name, email }) } else { rest.push(part.to_string()) }
        }
        typed.set(rest.join(", "));
    };
    if focus {
        Effect::new(move |_| if let Some(i) = input.get() { let _ = i.focus(); });
    }
    view! {
        <div class="to" on:click=move |_| if let Some(i) = input.get_untracked() { let _ = i.focus(); }>
            <span class="what">{move || c.t(label)}</span>
            <div class="chips">
                {move || list.get().into_iter().map(|p| {
                    let e = p.email.clone();
                    let bad = !p.email.contains('@') || !p.email.rsplit('@').next().is_some_and(|d| d.contains('.'));
                    view! { <span class="chip" class:bad=bad title=p.email.clone()><bdi>{p.show().to_string()}</bdi><button type="button" aria-label=move || c.t(REMOVE) on:click=move |_| { let e = e.clone(); list.update(|l| l.retain(|o| o.email != e)) }><Icon name="x"/></button></span> }
                }).collect_view()}
                <input node_ref=input type="text" autocomplete="off" spellcheck="false" aria-label=move || c.t(label) prop:value=typed
                    on:input=move |e| {
                        let t = value(&e);
                        typed.set(t.clone());
                        at.set(0);
                        if t.ends_with([',', ';']) { return take() }
                        spawn(async move {
                            if let Ok(p) = ask::<Vec<Person>>(Ask::People(t.clone())).await && typed.get_untracked() == t { found.set(p) }
                        });
                    }
                    on:keydown=move |e| {
                        let n = found.with_untracked(|f| f.len());
                        match e.key().as_str() {
                            "ArrowDown" if n > 0 => { e.prevent_default(); at.update(|a| *a = (*a + 1) % n) }
                            "ArrowUp" if n > 0 => { e.prevent_default(); at.update(|a| *a = (*a + n - 1) % n) }
                            "Enter" | "Tab" if n > 0 && !typed.get_untracked().trim().is_empty() => { e.prevent_default(); let p = found.with_untracked(|f| f[at.get_untracked().min(n - 1)].clone()); add(p) }
                            "Enter" => { e.prevent_default(); take() }
                            "Backspace" if typed.get_untracked().is_empty() => list.update(|l| { l.pop(); }),
                            "Escape" if n > 0 => { e.stop_propagation(); found.set(vec![]) }
                            _ => {}
                        }
                    }
                    on:blur=move |_| { take(); spawn(async move { wait(150).await; found.set(vec![]) }) }/>
            </div>
            {children()}
            <Show when=move || found.with(|f| !f.is_empty())>
                <div class="sheet people" role="listbox">
                    {move || found.get().into_iter().enumerate().map(|(i, p)| { let q = p.clone(); view! {
                        <button type="button" class="choice" role="option" aria-selected=move || (at.get() == i).to_string() class:on=move || at.get() == i on:mousedown=move |e| { e.prevent_default(); add(q.clone()) }><Face name=p.show().to_string() of=Some(format!("who/{}", b64(&p.email)))/><span class="lines"><b dir="auto">{p.show().to_string()}</b><small dir="ltr">{p.email.clone()}</small></span></button>
                    } }).collect_view()}
                </div>
            </Show>
        </div>
    }
}
/// The text between the tags, without the quoted email.
fn own_text(html: &str) -> String {
    let own = html.split("gmail_quote").next().unwrap_or("");
    let mut out = String::new();
    let mut inside = false;
    for ch in own.chars() {
        match ch {
            '<' => inside = true,
            '>' => { inside = false; out.push(' ') }
            c if !inside => out.push(c),
            _ => {}
        }
    }
    out
}
const SIGN: &str = "fw-sign";
fn signature(c: Ctx, account: i64) -> String {
    let s = c.start.with_untracked(|s| s.accounts.iter().find(|a| a.id == account).map(|a| a.signature.clone()).unwrap_or_default());
    if s.trim().is_empty() { String::new() } else { format!("<div class=\"{SIGN}\">{s}</div>") }
}

#[component]
pub fn Composer(draft: Draft) -> impl IntoView {
    let c = ctx();
    let id = RwSignal::new(draft.id);
    let account = RwSignal::new(draft.account);
    let (to, cc, bcc) = (RwSignal::new(draft.to.clone()), RwSignal::new(draft.cc.clone()), RwSignal::new(draft.bcc.clone()));
    let subject = RwSignal::new(draft.subject.clone());
    let files = RwSignal::new(draft.files.clone());
    let follow = RwSignal::new(draft.follow);
    let more = RwSignal::new(!draft.cc.is_empty() || !draft.bcc.is_empty());
    // A fresh email gets room to write and the signature, above a quoted one.
    let first = if draft.id == 0 { format!("<div dir=\"auto\"><br></div>{}{}", signature(c, draft.account), if draft.html.is_empty() { String::new() } else { format!("<br>{}", draft.html) }) } else { draft.html.clone() };
    let html = RwSignal::new(first.clone());
    let load = RwSignal::new(0u32);
    let sending = RwSignal::new(false);
    let sure = RwSignal::new(None::<i64>);
    let naming = RwSignal::new(false);
    let answers = draft.answers;
    let gather = move || Draft { id: id.get_untracked(), account: account.get_untracked(), to: to.get_untracked(), cc: cc.get_untracked(), bcc: bcc.get_untracked(), subject: subject.get_untracked(), html: html.get_untracked(), files: files.get_untracked(), answers, follow: follow.get_untracked(), changed: 0 };
    let saved = StoredValue::new(if draft.id == 0 { Draft { html: first, ..gather() } } else { gather() });
    let saving = StoredValue::new(false);
    let save = move || async move {
        let d = gather();
        if saving.get_value() || sending.get_untracked() || saved.with_value(|s| Draft { id: d.id, ..s.clone() } == d) {
            return;
        }
        saving.set_value(true);
        if let Ok(new) = ask::<i64>(Ask::SaveDraft(d.clone())).await {
            id.set(new);
            saved.set_value(Draft { id: new, ..d });
        }
        saving.set_value(false);
    };
    // Saved by itself a moment after the last change.
    let turn = StoredValue::new(0u32);
    Effect::new(move |_| {
        (account.track(), to.track(), cc.track(), bcc.track(), subject.track(), html.track(), files.track(), follow.track());
        turn.update_value(|t| *t += 1);
        let now = turn.get_value();
        spawn(async move {
            wait(1200).await;
            if turn.try_get_value() == Some(now) {
                save().await;
            }
        });
    });
    let close = move || spawn(async move {
        save().await;
        c.draft.set(None);
        c.changed.update(|n| *n += 1);
    });
    let send = move |at: i64, checked: bool| {
        if sending.get_untracked() {
            return;
        }
        let text = format!("{} {}", subject.get_untracked(), own_text(&html.get_untracked())).to_lowercase();
        let speaks = ["attached", "attachment", "مرفق", "adjunt", "anexo", "anexei", "ci-joint", "pièce jointe", "anhang", "angehängt", "allegat"].iter().any(|w| text.contains(w));
        if speaks && files.with_untracked(|f| f.is_empty()) && !checked {
            return sure.set(Some(at));
        }
        sending.set(true);
        spawn(async move {
            // A save that is still running must not bring the draft back later.
            while saving.get_value() {
                wait(50).await;
            }
            match ask::<i64>(Ask::Send { draft: gather(), at }).await {
                Ok(n) => {
                    c.draft.set(None);
                    c.fly.set(true);
                    let g = c.lang.get_untracked();
                    let undo = c.start.with_untracked(|s| s.settings.undo);
                    let text = if at > 0 { SCHEDULED.get(g).replace("{}", &full(at, g)) } else { SENDING.get(g).into() };
                    let back = (at > 0 || undo > 0).then_some(Back::Unsend(n));
                    c.show(Toast { bad: false, text, back }, if at > 0 { 8000 } else { undo.max(3) * 1000 });
                }
                Err(e) => {
                    sending.set(false);
                    c.fail(&e);
                }
            }
        });
    };
    let attach = move |new: Vec<Upload>| files.update(|f| f.extend(new));
    Effect::new(move |_| {
        // Files dropped on the window.
        if let Some(new) = c.dropped() {
            attach(new);
        }
    });
    let templates: RwSignal<Vec<Template>> = RwSignal::default();
    let fetch = move || spawn(async move { if let Ok(t) = ask(Ask::Templates).await { templates.set(t) } });
    fetch();
    let switch = move |new: i64| {
        let (old, fresh) = (signature(c, account.get_untracked()), signature(c, new));
        account.set(new);
        // The signature changes with the sender, unless the person has edited it.
        if !old.is_empty() && html.with_untracked(|h| h.contains(&old)) {
            html.update(|h| *h = h.replacen(&old, &fresh, 1));
            load.update(|n| *n += 1);
        }
    };
    let name = RwSignal::new(String::new());
    view! {
        <div class="shade write" on:keydown=move |e| {
            if e.key() == "Enter" && (e.ctrl_key() || e.meta_key()) { e.prevent_default(); send(0, false) }
            if e.key() == "Escape" { close() }
        }>
            <form class="composer" on:submit=|e| e.prevent_default()>
                <header>
                    <h2>{move || { let s = subject.get(); if s.trim().is_empty() { c.t(NEW).to_string() } else { s } }}</h2>
                    <Tool icon="trash" label=DISCARD on=move |_| {
                        sending.set(true);
                        spawn(async move {
                            let _ = ask::<()>(Ask::RemoveDraft(id.get_untracked())).await;
                            c.draft.set(None);
                            c.changed.update(|n| *n += 1);
                        })
                    }/>
                    <Tool icon="x" label=CLOSE on=move |_| close()/>
                </header>
                <Show when=move || { c.start.with(|s| s.accounts.len() > 1) }>
                    <label class="to"><span class="what">{move || c.t(FROM)}</span>
                        <select on:change=move |e| if let Ok(a) = value(&e).parse() { switch(a) }>
                            {move || c.start.with(|s| s.accounts.clone()).into_iter().map(|a| view! { <option value=a.id selected=move || account.get() == a.id>{if a.name.is_empty() { a.email.clone() } else { format!("{} ({})", a.name, a.email) }}</option> }).collect_view()}
                        </select>
                    </label>
                </Show>
                <Receivers label=TO list=to focus=draft.to.is_empty()>
                    <Show when=move || !more.get()><button type="button" class="quiet" on:click=move |_| more.set(true)>{move || format!("{} / {}", c.t(CC), c.t(BCC))}</button></Show>
                </Receivers>
                <Show when=move || more.get()>
                    <Receivers label=CC list=cc>""</Receivers>
                    <Receivers label=BCC list=bcc>""</Receivers>
                </Show>
                <label class="to"><span class="what">{move || c.t(SUBJECT)}</span><input type="text" dir="auto" prop:value=subject on:input=move |e| subject.set(value(&e))/></label>
                <div class="scroll"><Rich html load hint=WRITE_HERE focus=!draft.to.is_empty()/></div>
                <Show when=move || files.with(|f| !f.is_empty())>
                    <div class="files">{move || files.get().into_iter().enumerate().map(|(i, f)| view! {
                        <span class="chip"><Icon name="clip"/><bdi>{f.name}</bdi><small>{size(f.size)}</small><button type="button" aria-label=move || c.t(REMOVE) on:click=move |_| files.update(|f| { f.remove(i); })><Icon name="x"/></button></span>
                    }).collect_view()}</div>
                </Show>
                <Format/>
                <footer>
                    <button type="button" class="primary send" disabled=sending on:click=move |_| send(0, false)><Icon name="sent"/>{move || c.t(SEND)}</button>
                    <Menu icon="clock" label=SEND_LATER up=true><p class="cap">{move || c.t(SEND_LATER_NOTE)}</p><Times on=move |at| send(at, false)/></Menu>
                    <Tool icon="clip" label=ATTACH on=move |_| spawn(async move { if let Some(f) = c.check(call::<Vec<Upload>>("pick_files", serde_json::json!({})).await) { attach(f) } })/>
                    <Menu icon="page" label=TEMPLATES up=true>
                        <Show when=move || templates.with(|t| t.is_empty())><p class="cap">{move || c.t(NO_TEMPLATES)}</p></Show>
                        {move || templates.get().into_iter().map(|t| { let u = t.clone(); view! {
                            <div class="choice" role="button" tabindex="0" on:click=move |_| {
                                if subject.with_untracked(|s| s.is_empty()) { subject.set(u.subject.clone()) }
                                html.update(|h| *h = format!("{}{h}", u.html));
                                load.update(|n| *n += 1);
                            }><Icon name="page"/><span dir="auto">{t.name.clone()}</span><button type="button" class="tool" aria-label=move || c.t(REMOVE) on:click=move |e| { e.stop_propagation(); spawn(async move { c.check(ask::<()>(Ask::RemoveTemplate(t.id)).await); fetch() }) }><Icon name="x"/></button></div>
                        } }).collect_view()}
                        <button type="button" class="choice" on:click=move |_| { name.set(subject.get_untracked()); naming.set(true) }><Icon name="plus"/>{move || c.t(SAVE_TEMPLATE)}</button>
                    </Menu>
                    <i class="grow"></i>
                    <label class="remind"><Icon name="wait"/>
                        <select title=move || c.t(REMIND) aria-label=move || c.t(REMIND) on:change=move |e| follow.set(value(&e).parse().unwrap_or(0))>
                            {[0u32, 2, 3, 5, 7].map(|d| view! { <option value=d selected=move || follow.get() == d>{move || if d == 0 { c.t(REMIND_OFF).to_string() } else { c.fill(REMIND_DAYS, &d.to_string()) }}</option> }).collect_view()}
                        </select>
                    </label>
                </footer>
            </form>
            <Show when=move || sure.get().is_some()>
                <Dialog title=Signal::derive(move || c.t(ATTACH).into()) close=move |_| sure.set(None)>
                    <p>{move || c.t(NO_FILE_HINT)}</p>
                    <div class="buttons"><button type="button" class="primary" on:click=move |_| { let at = sure.get_untracked().unwrap_or(0); sure.set(None); send(at, true) }>{move || c.t(SEND)}</button><button type="button" on:click=move |_| sure.set(None)>{move || c.t(CANCEL)}</button></div>
                </Dialog>
            </Show>
            <Show when=move || naming.get()>
                <Dialog title=Signal::derive(move || c.t(SAVE_TEMPLATE).into()) close=move |_| naming.set(false)>
                    <form on:submit=move |e| {
                        e.prevent_default();
                        let own = html.with_untracked(|h| h.split("<div class=\"gmail_quote").next().unwrap_or("").split(&format!("<div class=\"{SIGN}")).next().unwrap_or("").to_string());
                        let t = Template { id: 0, name: name.get_untracked(), subject: subject.get_untracked(), html: own };
                        if t.name.trim().is_empty() { return }
                        naming.set(false);
                        spawn(async move { if c.check(ask::<i64>(Ask::SaveTemplate(t)).await).is_some() { c.say(D_SAVED) } fetch() });
                    }>
                        <label class="field"><span>{move || c.t(NAME)}</span><input dir="auto" prop:value=name on:input=move |e| name.set(value(&e))/></label>
                        <div class="buttons"><button class="primary">{move || c.t(SAVE)}</button></div>
                    </form>
                </Dialog>
            </Show>
        </div>
    }
}

/// Drafts and the outbox.
#[component]
pub fn Waiting(outbox: bool) -> impl IntoView {
    let c = ctx();
    let drafts: RwSignal<Option<Vec<Draft>>> = RwSignal::new(None);
    let out: RwSignal<Option<Vec<Outgoing>>> = RwSignal::new(None);
    Effect::new(move |_| {
        c.changed.track();
        c.draft.track();
        spawn(async move {
            if outbox {
                out.set(ask(Ask::Outbox).await.ok());
            } else {
                drafts.set(ask(Ask::Drafts).await.ok());
            }
        });
    });
    let line = move |d: &Draft| {
        let to = d.to.iter().map(|p| p.show().to_string()).collect::<Vec<_>>().join(", ");
        let text = own_text(&d.html).split_whitespace().collect::<Vec<_>>().join(" ").replace("&nbsp;", " ");
        view! { <span class="lines"><b dir="auto">{if d.subject.is_empty() { c.t(NO_SUBJECT).to_string() } else { d.subject.clone() }}</b><small dir="auto">{if to.is_empty() { text.chars().take(90).collect::<String>() } else { to }}</small></span> }
    };
    view! {
        <section class="page">
            <div class="bar"><button class="tool narrow" aria-label=move || c.t(MORE) on:click=move |_| c.side.set(true)><Icon name="menu"/></button><h1>{move || c.t(if outbox { OUTBOX } else { DRAFTS })}</h1></div>
            <div class="stack">
                {move || drafts.get().map(|all| if all.is_empty() { view! { <div class="empty"><Mark/><b>{c.t(EMPTY)}</b></div> }.into_any() } else { all.into_iter().map(|d| { let e = d.clone(); view! {
                    <div class="item"><button class="main" on:click=move |_| c.compose(e.clone())><Icon name="draft"/>{line(&d)}<time>{when(d.changed, c.lang.get())}</time></button>
                    <Tool icon="trash" label=DISCARD on=move |_| spawn(async move { c.check(ask::<()>(Ask::RemoveDraft(d.id)).await); c.changed.update(|n| *n += 1) })/></div>
                } }).collect_view().into_any() })}
                {move || out.get().map(|all| if all.is_empty() { view! { <div class="empty"><Mark/><b>{c.t(EMPTY)}</b></div> }.into_any() } else { all.into_iter().map(|o| { let (id, bad) = (o.id, !o.error.is_empty()); let code = o.error.clone(); view! {
                    <div class="item"><div class="main"><Icon name=if bad { "shield" } else { "clock" }/>{line(&o.draft)}</div>
                    <small class:bad=bad>{if bad { error(&code, c.lang.get()).to_string() } else { c.fill(SCHEDULED, &full(o.at, c.lang.get())) }}</small>
                    {bad.then(|| view! { <button on:click=move |_| spawn(async move { c.check(ask::<()>(Ask::Retry(id)).await); c.changed.update(|n| *n += 1) })>{c.t(TRY_AGAIN)}</button> })}
                    <button on:click=move |_| unsend(c, id)>{c.t(EDIT)}</button></div>
                } }).collect_view().into_any() })}
            </div>
        </section>
    }
}
pub fn unsend(c: Ctx, id: i64) {
    spawn(async move {
        if let Some(d) = c.check(ask::<Draft>(Ask::Unsend(id)).await) {
            c.changed.update(|n| *n += 1);
            c.compose(d);
        }
    });
}
