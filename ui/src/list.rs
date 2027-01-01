//! The list of conversations.
use crate::{api::*, parts::*};
use foldwing_shared::{text::*, *};
use leptos::prelude::*;

const GROUPS: [(Group, Tx, &str); 4] = [(Group::People, PEOPLE, "person"), (Group::News, NEWS, "news"), (Group::Receipts, RECEIPTS, "receipt"), (Group::Notices, NOTICES, "bell")];
pub fn title(c: Ctx, p: &Place) -> String {
    let t = match p {
        Place::Inbox => INBOX,
        Place::Pinned => PINNED,
        Place::Snoozed => SNOOZED,
        Place::FollowUp => FOLLOW,
        Place::Sent => SENT,
        Place::Archive => ARCHIVE_PLACE,
        Place::Junk => JUNK,
        Place::Trash => TRASH,
        Place::Everywhere => SEARCH,
        Place::Folder(f) => return c.start.with(|s| s.folders.iter().find(|x| x.id == *f).map(|f| crate::read::leaf(c, &f.name)).unwrap_or_default()),
        Place::Label(l) => return c.start.with(|s| s.labels.iter().find(|x| x.id == *l).map(|l| l.name.clone()).unwrap_or_default()),
    };
    c.t(t).into()
}
/// What the list really asks for: a search looks everywhere, and only the inbox has groups.
pub fn effective(c: Ctx) -> Query {
    let mut q = c.query.get();
    if !q.text.trim().is_empty() {
        if c.at_inbox() {
            if let Place::Folder(f) = q.place {
                q.account = c.start.with(|s| s.folders.iter().find(|x| x.id == f).map(|f| f.account));
            }
            q.place = Place::Everywhere;
        }
        q.group = None;
    }
    if !c.at_inbox() || !c.start.with(|s| s.settings.focus) {
        q.group = None;
    }
    q
}
pub fn watch(c: Ctx) {
    let asked = RwSignal::new(0u32);
    let load = move |q: Query, keep: bool| {
        let n = asked.get_untracked() + 1;
        asked.set(n);
        spawn(async move {
            // A reload shows as much as the person has scrolled to.
            let want = if keep { c.rows.with_untracked(|r| r.len()).max(1).div_ceil(PAGE) } else { 1 };
            let mut all: Vec<Row> = vec![];
            for i in 0..want {
                let Some(r) = c.check(ask::<Vec<Row>>(Ask::List(Query { skip: i * PAGE, ..q.clone() })).await) else { return };
                let end = r.len() < PAGE;
                all.extend(r);
                c.more.set(!end);
                if end {
                    break;
                }
            }
            if let Ok(n) = ask::<Counts>(Ask::Counts(q)).await {
                c.counts.set(n);
            }
            if asked.get_untracked() == n {
                if c.rows.with_untracked(|r| *r != all) {
                    c.rows.set(all);
                }
                c.loaded.set(true);
            }
        });
    };
    Effect::new(move |old: Option<Query>| {
        let q = effective(c);
        if old.as_ref() != Some(&q) {
            c.loaded.set(false);
            load(q.clone(), false);
        }
        q
    });
    Effect::new(move |_| {
        if c.changed.get() > 0 {
            load(untrack(|| effective(c)), true);
        }
    });
}

#[component]
pub fn List() -> impl IntoView {
    let c = ctx();
    let loading = RwSignal::new(false);
    let scroll = move |e: leptos::ev::Event| {
        let el: web_sys::Element = event_target(&e);
        if c.more.get_untracked() && !loading.get_untracked() && el.scroll_top() + el.client_height() * 2 > el.scroll_height() {
            loading.set(true);
            spawn(async move {
                let q = untrack(|| effective(c));
                let skip = c.rows.with_untracked(|r| r.len());
                if let Some(r) = c.check(ask::<Vec<Row>>(Ask::List(Query { skip, ..q })).await) {
                    c.more.set(r.len() == PAGE);
                    c.rows.update(|all| all.extend(r.into_iter().filter(|r| !all.iter().any(|a| a.id == r.id)).collect::<Vec<_>>()));
                }
                loading.set(false);
            });
        }
    };
    let searching = move || c.query.with(|q| !q.text.trim().is_empty());
    let grouped = move || c.at_inbox() && !searching() && c.start.with(|s| s.settings.focus);
    view! {
        <section class="list" class:compact=move || c.start.with(|s| s.settings.compact)>
            <div class="find">
                <button class="tool narrow" aria-label=move || c.t(MORE) on:click=move |_| c.side.update(|s| *s = !*s)><Icon name="menu"/></button>
                <label class="search" title=move || c.t(SEARCH_TIPS)>
                    <Icon name="search"/>
                    <input id="search" type="search" dir="auto" placeholder=move || c.t(SEARCH) prop:value=move || c.query.with(|q| q.text.clone())
                        on:input=move |e| { let t = value(&e); c.query.update(|q| q.text = t) }
                        on:keydown=move |e| if e.key() == "Escape" { c.query.update(|q| q.text.clear()); let el: web_sys::HtmlElement = event_target(&e); let _ = el.blur(); }/>
                </label>
            </div>
            <Show when=move || c.picked.with(|p| p.is_empty()) fallback=move || view! { <div class="bar"><b>{move || c.fill(SELECTED, &c.picked.with(|p| p.len()).to_string())}</b><i class="grow"></i><crate::read::Actions/><Tool icon="x" label=CLOSE on=move |_| c.picked.set(vec![])/></div> }>
                <div class="bar">
                    <h1>{move || c.query.with(|q| title(c, &q.place))}</h1>
                    <button class="pill" class:on=move || c.query.with(|q| q.unread) aria-pressed=move || c.query.with(|q| q.unread).to_string() on:click=move |_| c.query.update(|q| q.unread = !q.unread)>{move || c.t(UNREAD_ONLY)}</button>
                    <Menu icon="filter" label=VIEWS>
                        {[(Place::Pinned, "pin"), (Place::Snoozed, "clock"), (Place::FollowUp, "wait")].map(|(p, icon)| { let (a, b) = (p.clone(), p.clone()); view! {
                            <button class="choice" class:on=move || c.query.with(|q| q.place == a) on:click=move |_| { let p = p.clone(); c.visit(|q| { q.place = p; q.group = None; q.text.clear(); q.unread = false }) }><Icon name=icon/><span>{title(c, &b)}</span>
                                {move || { let n = c.counts.with(|n| match b { Place::Snoozed => n.snoozed, Place::FollowUp => n.follow, _ => 0 }); (n > 0).then(|| view! { <em>{n}</em> }) }}</button>
                        } })}
                        <button class="choice" on:click=move |_| c.go(Page::Files)><Icon name="clip"/><span>{move || c.t(FILES)}</span></button>
                        <button class="choice" on:click=move |_| c.go(Page::Drafts)><Icon name="draft"/><span>{move || c.t(DRAFTS_HERE)}</span>{move || { let n = c.counts.with(|n| n.drafts); (n > 0).then(|| view! { <em>{n}</em> }) }}</button>
                    </Menu>
                </div>
            </Show>
            <Show when=grouped>
                <div class="groups" role="tablist">
                    {GROUPS.iter().enumerate().map(|(i, (g, t, icon))| view! {
                        <button role="tab" class:on=move || c.query.with(|q| q.group == Some(*g)) aria-selected=move || c.query.with(|q| q.group == Some(*g)).to_string() on:click=move |_| c.visit(|q| q.group = Some(*g))>
                            <Icon name=*icon/><span>{move || c.t(*t)}</span>
                            {move || { let n = c.counts.with(|c| c.groups[i]); (n > 0).then(|| view! { <em>{n}</em> }) }}
                        </button>
                    }).collect_view()}
                </div>
            </Show>
            <Show when=move || c.role() == Some(Role::Drafts) && c.counts.with(|n| n.drafts > 0)>
                <button class="here" on:click=move |_| c.go(Page::Drafts)><Icon name="draft"/><span>{move || c.t(DRAFTS_HERE)}</span><em>{move || c.counts.with(|n| n.drafts)}</em></button>
            </Show>
            <div class="rows" on:scroll=scroll>
                <For each=move || c.rows.get() key=|r| r.clone() let:r><Line r/></For>
                <Show when=move || c.loaded.get() && c.rows.with(|r| r.is_empty())>
                    <div class="empty">
                        <Mark/>
                        {move || if searching() {
                            view! { <b>{c.fill(NOT_FOUND, &c.query.with(|q| q.text.clone()))}</b><small>{c.t(SEARCH_TIPS)}</small> }.into_any()
                        } else if c.at_inbox() {
                            view! { <b>{c.t(EMPTY_INBOX)}</b><small>{c.t(EMPTY_INBOX_MORE)}</small> }.into_any()
                        } else {
                            view! { <b>{c.t(EMPTY)}</b> }.into_any()
                        }}
                    </div>
                </Show>
            </div>
        </section>
    }
}
#[component]
fn Line(r: Row) -> impl IntoView {
    let c = ctx();
    let id = r.id;
    let on = move || c.open.get() == Some(id);
    let picked = move || c.picked.with(|p| p.contains(&id));
    let toggle = move || c.picked.update(|p| if let Some(i) = p.iter().position(|x| *x == id) { p.remove(i); } else { p.push(id) });
    let labels = r.labels.clone();
    let several = move || c.start.with(|s| s.accounts.len() > 1) && c.query.with(|q| q.account.is_none());
    let account = r.account;
    let color = move || c.start.with(|s| s.accounts.iter().find(|a| a.id == account).and_then(|a| s.profiles.iter().find(|p| p.id == a.profile)).map(|p| p.color.clone()).unwrap_or_default());
    let pinned = r.pinned;
    view! {
        <div class="row" id=format!("row{id}") class:unread=r.unread class:on=on class:picked=picked role="button" tabindex="0"
            on:click=move |e| if e.ctrl_key() || e.meta_key() { toggle() } else { c.read(id) }
            on:keydown=move |e| if e.key() == "Enter" { c.read(id) }>
            <button class="pick" role="checkbox" aria-checked=move || picked().to_string() aria-label=r.people.clone() on:click=move |e| { e.stop_propagation(); toggle() }>
                <Face name=r.people.clone() of=r.face.map(|f| format!("face/{f}"))/><span class="tick"><Icon name="check"/></span>
            </button>
            <div class="lines">
                <div class="top">
                    <Show when=several><i class="dot" data-accent=color></i></Show>
                    <b class="who" dir="auto">{r.people.clone()}</b>
                    {(r.count > 1).then(|| view! { <span class="count">{r.count}</span> })}
                    <time>{move || when(r.date, c.lang.get())}</time>
                </div>
                <div class="what" dir="auto">{if r.subject.is_empty() { c.t(NO_SUBJECT).to_string() } else { r.subject.clone() }}</div>
                <div class="under">
                    <span class="taste" dir="auto">{r.snippet.clone()}</span>
                    {r.files.then(|| view! { <Icon name="clip"/> })}
                    {r.pinned.then(|| view! { <span class="lit"><Icon name="pin"/></span> })}
                </div>
                {(!labels.is_empty() || r.waiting.is_some() || r.snoozed.is_some()).then(|| view! {
                    <div class="tags">
                        {r.waiting.map(|w| view! { <span class="tag"><Icon name="wait"/>{move || c.fill(WAITING_SINCE, &when(w, c.lang.get()))}</span> })}
                        {r.snoozed.map(|w| view! { <span class="tag"><Icon name="clock"/>{move || c.fill(SNOOZED_UNTIL, &when_later(w, c.lang.get()))}</span> })}
                        <Labels ids=labels.clone()/>
                    </div>
                })}
            </div>
            <div class="quick">
                <Quick icon="archive" label=ARCHIVE on=move || c.act(vec![id], Act::Archive)/>
                <Quick icon="trash" label=DELETE on=move || c.act(vec![id], Act::Trash)/>
                <Quick icon="pin" label=if pinned { UNPIN } else { PIN } on=move || c.act(vec![id], Act::Pin(!pinned))/>
            </div>
        </div>
    }
}
#[component]
fn Quick(icon: &'static str, label: Tx, on: impl Fn() + 'static) -> impl IntoView {
    let c = ctx();
    view! { <button class="tool" tabindex="-1" title=move || c.t(label) aria-label=move || c.t(label) on:click=move |e| { e.stop_propagation(); on() }><Icon name=icon/></button> }
}
#[component]
pub fn Labels(ids: Vec<i64>) -> impl IntoView {
    let c = ctx();
    move || {
        let all = c.start.with(|s| s.labels.clone());
        ids.iter().filter_map(|i| all.iter().find(|l| l.id == *i).cloned()).map(|l| view! { <span class="tag own" data-accent=l.color dir="auto">{l.name}</span> }).collect_view()
    }
}
