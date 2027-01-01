//! The settings.
use crate::{api::*, list, parts::*, read::folder_name, write::{Format, Rich}};
use foldwing_shared::{text::*, *};
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq)]
enum Tab { Accounts, Look, Reading, Notify, Sorting, About }
#[component]
pub fn Settings() -> impl IntoView {
    let c = ctx();
    let tab = RwSignal::new(Tab::Accounts);
    view! {
        <section class="page settings">
            <div class="bar"><button class="tool narrow" aria-label=move || c.t(MORE) on:click=move |_| c.side.set(true)><Icon name="menu"/></button><h1>{move || c.t(SETTINGS)}</h1></div>
            <nav class="tabs">{[(Tab::Accounts, T_ACCOUNTS), (Tab::Look, T_LOOK), (Tab::Reading, T_READING), (Tab::Notify, NOTIFY), (Tab::Sorting, T_SORTING), (Tab::About, T_ABOUT)].map(|(t, x)| view! { <button class:on=move || tab.get() == t on:click=move |_| tab.set(t)>{move || c.t(x)}</button> }).collect_view()}</nav>
            <div class="stack">{move || match tab.get() {
                Tab::Accounts => view! { <Accounts/> }.into_any(),
                Tab::Look => view! { <Look/> }.into_any(),
                Tab::Reading => view! { <Reading/> }.into_any(),
                Tab::Notify => view! { <Notify/> }.into_any(),
                Tab::Sorting => view! { <Sorting/> }.into_any(),
                Tab::About => view! { <About/> }.into_any(),
            }}</div>
        </section>
    }
}
/// One choice out of a few, side by side.
#[component]
fn Choose<T: Clone + PartialEq + Send + Sync + 'static>(label: Tx, #[prop(optional)] more: Option<Tx>, all: Vec<(T, Signal<String>)>, #[prop(into)] now: Signal<T>, #[prop(into)] set: Callback<T>) -> impl IntoView {
    let c = ctx();
    view! {
        <div class="line"><span class="words"><b>{move || c.t(label)}</b>{more.map(|m| view! { <small>{move || c.t(m)}</small> })}</span>
            <div class="segments" role="radiogroup" aria-label=move || c.t(label)>{all.into_iter().map(|(v, name)| { let (a, b) = (v.clone(), v.clone()); view! {
                <button role="radio" class:on=move || now.get() == a aria-checked=move || (now.get() == b).to_string() on:click=move |_| set.run(v.clone())>{name}</button>
            } }).collect_view()}</div>
        </div>
    }
}
fn say(c: Ctx, t: Tx) -> Signal<String> {
    Signal::derive(move || c.t(t).into())
}
fn count(c: Ctx, t: Tx, n: u32) -> Signal<String> {
    Signal::derive(move || c.fill(t, &n.to_string()))
}
#[component]
fn Look() -> impl IntoView {
    let c = ctx();
    let s = move || c.settings();
    view! {
        <label class="line"><span class="words"><b>{move || c.t(LANGUAGE)}</b></span>
            <select on:change=move |e| { let v = value(&e); c.change(|s| s.lang = v) }>
                <option value="" selected=move || s().lang.is_empty()>{move || c.t(AUTO_LANGUAGE)}</option>
                {Lang::ALL.map(|l| view! { <option value=l.code() selected=move || s().lang == l.code()>{l.name()}</option> }).collect_view()}
            </select>
        </label>
        <Choose label=THEME all=vec![("auto".to_string(), say(c, AUTO)), ("light".into(), say(c, LIGHT)), ("dark".into(), say(c, DARK))] now=Signal::derive(move || s().theme) set=move |v| c.change(|s| s.theme = v)/>
        <div class="line"><span class="words"><b>{move || c.t(ACCENT)}</b></span>
            <div class="colors">{ACCENTS.map(|a| view! { <button data-accent=a aria-label=a aria-pressed=move || (s().accent == a).to_string() class:on=move || s().accent == a on:click=move |_| c.change(|s| s.accent = a.into())></button> }).collect_view()}</div>
        </div>
        <Choose label=DENSITY all=vec![(false, say(c, ROOMY)), (true, say(c, COMPACT))] now=Signal::derive(move || s().compact) set=move |v| c.change(|s| s.compact = v)/>
        <Switch label=FOCUS more=FOCUS_MORE on=Signal::derive(move || s().focus) set=move |v| c.change(|s| s.focus = v)/>
    }
}
#[component]
fn Reading() -> impl IntoView {
    let c = ctx();
    let held = RwSignal::new(0u64);
    spawn(async move { held.set(ask(Ask::Learned).await.unwrap_or(0)) });
    let s = move || c.settings();
    view! {
        <Switch label=PICTURES more=PICTURES_MORE on=Signal::derive(move || s().images) set=move |v| c.change(|s| s.images = v)/>
        <Switch label=FACES more=FACES_MORE on=Signal::derive(move || s().faces) set=move |v| { look_again(); c.change(|s| s.faces = v) }/>
        <Switch label=DARK_MAIL on=Signal::derive(move || s().dark_mail) set=move |v| c.change(|s| s.dark_mail = v)/>
        <Show when=move || { held.get() > 0 }><div class="line"><span class="words"><b>{move || c.t(LANGUAGES_HELD)}</b><small>{move || size(held.get())}</small></span><button on:click=move |_| spawn(async move { match ask::<()>(Ask::Forget).await { Ok(()) => held.set(0), Err(e) => c.fail(&e) } })>{move || c.t(REMOVE)}</button></div></Show>
        <Choose label=UNDO_TIME all=vec![(0, say(c, OFF)), (5, count(c, SECONDS, 5)), (10, count(c, SECONDS, 10)), (30, count(c, SECONDS, 30))] now=Signal::derive(move || s().undo) set=move |v| c.change(|s| s.undo = v)/>
        <Choose label=FOLLOW_DEFAULT more=FOLLOW_DEFAULT_MORE all=vec![(0, say(c, OFF)), (2, count(c, REMIND_DAYS, 2)), (3, count(c, REMIND_DAYS, 3)), (7, count(c, REMIND_DAYS, 7))] now=Signal::derive(move || s().follow) set=move |v| c.change(|s| s.follow = v)/>
        <Choose label=KEEP more=KEEP_MORE all=vec![(30, count(c, DAYS, 30)), (365, say(c, ONE_YEAR)), (0, say(c, EVERYTHING))] now=Signal::derive(move || s().keep) set=move |v| c.change(|s| s.keep = v)/>
    }
}
#[component]
fn Notify() -> impl IntoView {
    let c = ctx();
    let s = move || c.settings();
    view! {
        <Switch label=NOTIFY on=Signal::derive(move || s().notify) set=move |v| c.change(|s| s.notify = v)/>
        <Show when=move || s().notify>
            <Switch label=NOTIFY_PEOPLE on=Signal::derive(move || s().people_only) set=move |v| c.change(|s| s.people_only = v)/>
            <div class="line"><span class="words"><small>{move || c.t(TRY_MORE)}</small></span>
                <button on:click=move |_| spawn(async move { c.check(call::<()>("try_notification", serde_json::json!({})).await); })>{move || c.t(TRY_NOTIFY)}</button></div>
        </Show>
        <Switch label=STAY more=STAY_MORE on=Signal::derive(move || s().stay) set=move |v| c.change(|s| s.stay = v)/>
    }
}
fn clock(m: u32) -> String {
    format!("{:02}:{:02}", m / 60, m % 60)
}
fn minutes(t: &str) -> Option<u32> {
    let (h, m) = t.split_once(':')?;
    Some(h.parse::<u32>().ok()? * 60 + m.parse::<u32>().ok()?)
}
/// A weekday's short name. Day 0 is Sunday.
fn weekday(d: usize, l: Lang) -> String {
    let date = js_sys::Date::new_with_year_month_day(2023, 0, 1 + d as i32);
    let o = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&o, &"weekday".into(), &"short".into());
    date.to_locale_date_string(l.code(), &o).into()
}
#[component]
fn Accounts() -> impl IntoView {
    let c = ctx();
    let save_profile = move |p: Profile| spawn(async move {
        c.check(ask::<i64>(Ask::SaveProfile(p)).await);
        c.refresh().await;
    });
    let shared = RwSignal::new(None::<i64>);
    let address = RwSignal::new(String::new());
    view! {
        <For each=move || c.start.with(|s| s.accounts.clone()) key=|a| (a.id, a.kind, a.profile) let:a><AccountCard a shared/></For>
        <button class="center" on:click=move |_| c.adding.set(true)><Icon name="plus"/>{move || c.t(ADD_ACCOUNT)}</button>
        <h2>{move || c.t(PROFILES)}</h2><p class="soft">{move || c.t(PROFILES_MORE)}</p>
        <For each=move || c.start.with(|s| s.profiles.clone()) key=|p| p.clone() let:p>{
            let many = move || c.start.with(|s| s.profiles.len() > 1);
            let (id, color, hours) = (p.id, p.color.clone(), p.hours);
            let p = StoredValue::new(p);
            let edit = move |f: &dyn Fn(&mut Profile)| { let mut n = p.get_value(); f(&mut n); save_profile(n) };
            view! {
                <div class="card">
                    <div class="line"><input class="title" dir="auto" aria-label=move || c.t(NAME) prop:value=move || p.with_value(|p| c.profile_name(p)) on:change=move |e| { let v = value(&e).trim().to_string(); if !v.is_empty() { edit(&|p| p.name = v.clone()) } }/>
                        <div class="colors">{ACCENTS.map(|a| view! { <button data-accent=a aria-label=a class:on={color == a} on:click=move |_| edit(&|p| p.color = a.into())></button> }).collect_view()}</div>
                        <Show when=many><Tool icon="trash" label=REMOVE on=move |_| spawn(async move { c.check(ask::<()>(Ask::RemoveProfile(id)).await); c.visit_profile_gone(id); c.refresh().await })/></Show>
                    </div>
                    <Switch label=HOURS on=Signal::derive(move || hours) set=move |v| edit(&|p| p.hours = v)/>
                    <Show when=move || hours>
                        <div class="line hours"><input type="time" prop:value=move || clock(p.with_value(|p| p.from)) on:change=move |e| if let Some(m) = minutes(&value(&e)) { edit(&|p| p.from = m) }/>"–"<input type="time" prop:value=move || clock(p.with_value(|p| p.to)) on:change=move |e| if let Some(m) = minutes(&value(&e)) { edit(&|p| p.to = m) }/>
                            <div class="chips">{(0..7).map(|d| view! { <button class="pill" class:on={p.with_value(|p| p.days[d])} on:click=move |_| edit(&|p| p.days[d] = !p.days[d])>{move || weekday(d, c.lang.get())}</button> }).collect_view()}</div>
                        </div>
                    </Show>
                </div>
            }
        }</For>
        <button class="center" on:click=move |_| save_profile(Profile { name: c.t(NEW_PROFILE).into(), color: ACCENTS[c.start.with_untracked(|s| s.profiles.len()) % 6].into(), from: 480, to: 1020, days: [true; 7], ..Default::default() })><Icon name="plus"/>{move || c.t(NEW_PROFILE)}</button>
        <h2>{move || c.t(REGISTRATION)}</h2><p class="soft">{move || c.t(REGISTRATION_MORE)}</p>
        <label class="field"><span>"Microsoft"</span><input dir="ltr" spellcheck="false" prop:value=move || c.settings().microsoft_id on:change=move |e| { let v = value(&e).trim().to_string(); c.change(|s| s.microsoft_id = v) }/></label>
        <Show when=move || shared.get().is_some()>
            <Dialog title=say(c, SHARED) close=move |_| shared.set(None)>
                <form on:submit=move |e| { e.prevent_default(); let (owner, email) = (shared.get_untracked().unwrap_or(0), address.get_untracked()); spawn(async move {
                    if c.check(ask::<i64>(Ask::AddShared { owner, email }).await).is_some() { shared.set(None); address.set(String::new()); c.refresh().await }
                }) }>
                    <p>{move || c.t(SHARED_MORE)}</p>
                    <label class="field"><span>{move || c.t(EMAIL)}</span><input type="email" dir="ltr" required prop:value=address on:input=move |e| address.set(value(&e))/></label>
                    <div class="buttons"><button class="primary">{move || c.t(OPEN)}</button></div>
                </form>
            </Dialog>
        </Show>
    }
}
impl Ctx {
    fn visit_profile_gone(self, id: i64) {
        if self.query.with_untracked(|q| q.profile == Some(id)) {
            self.query.update(|q| q.profile = None);
        }
    }
}
#[component]
fn AccountCard(a: Account, shared: RwSignal<Option<i64>>) -> impl IntoView {
    let c = ctx();
    let id = a.id;
    let open = RwSignal::new(false);
    let sure = RwSignal::new(false);
    let name = RwSignal::new(a.name.clone());
    let sign = RwSignal::new(a.signature.clone());
    let load = RwSignal::new(0);
    let away: RwSignal<Option<Away>> = RwSignal::new(None);
    let trouble = move || c.start.with(|s| s.statuses.iter().find(|s| s.account == id).map(|s| s.error.clone()).unwrap_or_default());
    let microsoft = a.kind == Kind::Microsoft;
    let owns = microsoft && a.owner.is_none();
    let a = StoredValue::new(a);
    let save = move |f: &dyn Fn(&mut Account)| {
        let mut n = a.get_value();
        n.name = name.get_untracked();
        n.signature = sign.get_untracked();
        f(&mut n);
        a.set_value(n.clone());
        spawn(async move {
            if c.check(ask::<i64>(Ask::SaveAccount(n)).await).is_some() { c.say(D_SAVED) }
            c.refresh().await;
        });
    };
    view! {
        <div class="card">
            <button class="line main" aria-expanded=move || open.get().to_string() on:click=move |_| {
                open.update(|o| *o = !*o);
                if owns && away.get_untracked().is_none() { spawn(async move { away.set(ask(Ask::Away(id)).await.ok()) }) }
            }><Face name=a.with_value(|a| a.email.clone()) of=Some(format!("own/{id}"))/><span class="words"><b><bdi>{a.with_value(|a| a.email.clone())}</bdi></b>
                <Show when=move || !trouble().is_empty()><small class="bad">{move || error(&trouble(), c.lang.get())}</small></Show></span><Icon name="down"/></button>
            <Show when=move || open.get()>
                <label class="field"><span>{move || c.t(YOUR_NAME)}</span><input dir="auto" prop:value=name on:input=move |e| name.set(value(&e))/></label>
                <label class="field"><span>{move || c.t(PROFILE)}</span><select on:change=move |e| { let p = value(&e).parse().unwrap_or(0i64); if p > 0 { save(&|a| a.profile = p) } }>{move || c.start.with(|s| s.profiles.clone()).into_iter().map(|p| view! { <option value=p.id selected={a.with_value(|a| a.profile) == p.id}>{c.profile_name(&p)}</option> }).collect_view()}</select></label>
                <div class="field"><span>{move || c.t(SIGNATURE)}</span><div class="box"><Rich html=sign load hint=SIGNATURE/><Format/></div></div>
                <div class="buttons"><button class="primary" on:click=move |_| save(&|_| {})>{move || c.t(SAVE)}</button>
                    {owns.then(|| view! { <button on:click=move |_| shared.set(Some(id))>{move || c.t(SHARED)}</button> })}
                    <Show when=move || matches!(trouble().as_str(), "password" | "sign-in" | "needs-admin")><button on:click=move |_| c.adding.set(true)>{move || c.t(SIGN_IN_AGAIN)}</button></Show>
                    <button class="danger" on:click=move |_| sure.set(true)>{move || c.t(REMOVE_ACCOUNT)}</button></div>
                <Show when=move || away.with(|a| a.is_some())>
                    {let get = move || away.get().unwrap_or_default(); let set = move |f: &dyn Fn(&mut Away)| away.update(|a| if let Some(a) = a { f(a) }); view! {
                        <Switch label=AWAY on=Signal::derive(move || get().on) set=move |v| set(&|a| a.on = v)/>
                        <label class="field"><span>{move || c.t(AWAY_IN)}</span><textarea dir="auto" rows="3" prop:value=move || get().inside on:change=move |e| { let v = value(&e); set(&|a| a.inside = v.clone()) }></textarea></label>
                        <label class="field"><span>{move || c.t(AWAY_OUT)}</span><textarea dir="auto" rows="3" prop:value=move || get().outside on:change=move |e| { let v = value(&e); set(&|a| a.outside = v.clone()) }></textarea></label>
                        <div class="buttons"><button on:click=move |_| { let w = get(); spawn(async move { if c.check(ask::<()>(Ask::SetAway { account: id, away: w }).await).is_some() { c.say(D_SAVED) } }) }>{move || c.t(SAVE)}</button></div>
                    }}
                </Show>
            </Show>
            <Show when=move || sure.get()>
                <Dialog title=say(c, REMOVE_ACCOUNT) close=move |_| sure.set(false)>
                    <p>{move || c.t(REMOVE_ACCOUNT_SURE)}</p>
                    <div class="buttons"><button class="danger" on:click=move |_| { sure.set(false); spawn(async move { c.check(ask::<()>(Ask::RemoveAccount(id)).await); c.query.update(|q| q.account = None); c.close(); c.refresh().await }) }>{move || c.t(REMOVE)}</button><button on:click=move |_| sure.set(false)>{move || c.t(CANCEL)}</button></div>
                </Dialog>
            </Show>
        </div>
    }
}
#[component]
fn Sorting() -> impl IntoView {
    let c = ctx();
    let rules: RwSignal<Vec<Rule>> = RwSignal::default();
    let get = move || spawn(async move { if let Some(r) = c.check(ask(Ask::Rules).await) { rules.set(r) } });
    get();
    let (part, has, deed) = (RwSignal::new(0usize), RwSignal::new(String::new()), RwSignal::new("read".to_string()));
    const PARTS: [(Part, Tx); 4] = [(Part::From, FROM), (Part::To, TO), (Part::Subject, SUBJECT), (Part::Text, TEXT)];
    let act_name = move |a: &Act| match a {
        Act::Read(_) => c.t(MARK_READ).to_string(),
        Act::Pin(_) => c.t(PIN).into(),
        Act::Archive => c.t(ARCHIVE).into(),
        Act::Trash => c.t(DELETE).into(),
        Act::Label(l, _) => format!("{}: {}", c.t(LABEL), list::title(c, &Place::Label(*l))),
        Act::Move(f) => format!("{}: {}", c.t(MOVE_TO), list::title(c, &Place::Folder(*f))),
        _ => String::new(),
    };
    let parse = |s: &str| Some(match s.split_once(':') {
        Some(("label", n)) => Act::Label(n.parse().ok()?, true),
        Some(("move", n)) => Act::Move(n.parse().ok()?),
        _ => match s { "read" => Act::Read(true), "pin" => Act::Pin(true), "archive" => Act::Archive, _ => Act::Trash },
    });
    let fresh = RwSignal::new(String::new());
    view! {
        <h2>{move || c.t(RULES)}</h2><p class="soft">{move || c.t(RULES_MORE)}</p>
        {move || rules.get().into_iter().map(|r| { let p = PARTS.iter().find(|p| p.0 == r.part).map_or(FROM, |p| p.1); view! {
            <div class="item"><div class="main"><Icon name="sync"/><span>{c.t(RULE_IF)}" "<b>{c.t(p)}</b>" "{c.t(RULE_HAS)}" "<b><bdi>{r.contains.clone()}</bdi></b>", "{c.t(RULE_THEN)}" "{r.actions.iter().map(act_name).collect::<Vec<_>>().join(", ")}</span></div>
            <Tool icon="trash" label=REMOVE on=move |_| spawn(async move { c.check(ask::<()>(Ask::RemoveRule(r.id)).await); get() })/></div>
        } }).collect_view()}
        <form class="card rule" on:submit=move |e| { e.prevent_default(); let Some(a) = parse(&deed.get_untracked()) else { return }; let r = Rule { id: 0, part: PARTS[part.get_untracked()].0, contains: has.get_untracked(), actions: vec![a] }; if r.contains.trim().is_empty() { return } spawn(async move { c.check(ask::<i64>(Ask::SaveRule(r)).await); has.set(String::new()); get() }) }>
            <span>{move || c.t(RULE_IF)}</span>
            <select on:change=move |e| part.set(value(&e).parse().unwrap_or(0))>{PARTS.iter().enumerate().map(|(i, p)| { let t = p.1; view! { <option value=i>{move || c.t(t)}</option> } }).collect_view()}</select>
            <span>{move || c.t(RULE_HAS)}</span>
            <input dir="auto" aria-label=move || c.t(RULE_HAS) prop:value=has on:input=move |e| has.set(value(&e))/>
            <span>{move || c.t(RULE_THEN)}</span>
            <select on:change=move |e| deed.set(value(&e))>
                {[("read", MARK_READ), ("archive", ARCHIVE), ("pin", PIN), ("trash", DELETE)].map(|(v, t)| view! { <option value=v>{move || c.t(t)}</option> }).collect_view()}
                {move || c.start.with(|s| s.labels.clone()).into_iter().map(|l| view! { <option value=format!("label:{}", l.id)>{format!("{}: {}", c.t(LABEL), l.name)}</option> }).collect_view()}
                {move || c.start.with(|s| s.folders.iter().filter(|f| !matches!(f.role, Role::Inbox | Role::Sent | Role::Drafts | Role::All)).cloned().collect::<Vec<_>>()).into_iter().map(|f| view! { <option value=format!("move:{}", f.id)>{format!("{}: {}", c.t(MOVE_TO), folder_name(c, &f))}</option> }).collect_view()}
            </select>
            <button class="primary">{move || c.t(ADD)}</button>
        </form>
        <h2>{move || c.t(LABELS)}</h2>
        <For each=move || c.start.with(|s| s.labels.clone()) key=|l| l.clone() let:l>{ let l = StoredValue::new(l); let save = move |f: &dyn Fn(&mut Label)| { let mut n = l.get_value(); f(&mut n); spawn(async move { c.check(ask::<i64>(Ask::SaveLabel(n)).await); c.refresh().await }) }; view! {
            <div class="item"><input class="title" dir="auto" aria-label=move || c.t(NAME) prop:value=l.with_value(|l| l.name.clone()) on:change=move |e| { let v = value(&e).trim().to_string(); if !v.is_empty() { save(&|l| l.name = v.clone()) } }/>
                <div class="colors">{ACCENTS.map(|a| view! { <button data-accent=a aria-label=a class:on={l.with_value(|l| l.color == a)} on:click=move |_| save(&|l| l.color = a.into())></button> }).collect_view()}</div>
                <Tool icon="trash" label=REMOVE on=move |_| spawn(async move { c.check(ask::<()>(Ask::RemoveLabel(l.with_value(|l| l.id))).await); c.refresh().await })/></div>
        } }</For>
        <form class="card rule" on:submit=move |e| { e.prevent_default(); let name = fresh.get_untracked().trim().to_string(); if name.is_empty() { return } fresh.set(String::new()); spawn(async move { let color = ACCENTS[c.start.with_untracked(|s| s.labels.len()) % 6].into(); c.check(ask::<i64>(Ask::SaveLabel(Label { id: 0, name, color })).await); c.refresh().await }) }>
            <input dir="auto" placeholder=move || c.t(NEW_LABEL) prop:value=fresh on:input=move |e| fresh.set(value(&e))/><button class="primary">{move || c.t(ADD)}</button>
        </form>
    }
}
#[component]
fn About() -> impl IntoView {
    let c = ctx();
    view! {
        <div class="about"><Mark/><div><h2>"Foldwing"</h2><p class="soft">{move || c.fill(VERSION, &c.start.with(|s| s.version.clone()))}</p></div></div>
        <p>{move || c.t(ABOUT_TEXT)}</p>
        <div class="buttons"><button on:click=move |_| c.link(REPO.into())><Icon name="globe"/>{move || c.t(SOURCE)}</button><button on:click=move |_| spawn(crate::look_for_update(c, true))><Icon name="sync"/>{move || c.t(CHECK_NOW)}</button><button on:click=move |_| c.keys.set(true)>{move || c.t(SHORTCUTS)}</button></div>
        <Switch label=UPDATES on=Signal::derive(move || c.settings().updates) set=move |v| c.change(|s| s.updates = v)/>
    }
}
