//! Every file from every email, in one place.
use crate::{api::*, parts::*, read::File};
use foldwing_shared::{text::*, *};
use leptos::prelude::*;

#[component]
pub fn Files() -> impl IntoView {
    let c = ctx();
    let text = RwSignal::new(String::new());
    let sort = RwSignal::new(Sort::Any);
    let all: RwSignal<Vec<Attachment>> = RwSignal::default();
    let (more, loaded) = (RwSignal::new(false), RwSignal::new(false));
    let get = move |skip: usize| spawn(async move {
        let (t, s) = (text.get_untracked(), sort.get_untracked());
        if let Some(r) = c.check(ask::<Vec<Attachment>>(Ask::Attachments { text: t.clone(), sort: s, skip }).await) && text.get_untracked() == t && sort.get_untracked() == s {
            more.set(r.len() == PAGE);
            if skip == 0 { all.set(r) } else { all.update(|a| a.extend(r)) }
            loaded.set(true);
        }
    });
    Effect::new(move |_| {
        (text.track(), sort.track());
        get(0);
    });
    view! {
        <section class="page">
            <div class="bar"><button class="tool narrow" aria-label=move || c.t(MORE) on:click=move |_| c.side.set(true)><Icon name="menu"/></button><h1>{move || c.t(FILES)}</h1></div>
            <div class="tools">
                <label class="search"><Icon name="search"/><input type="search" dir="auto" placeholder=move || c.t(FILES_SEARCH) prop:value=text on:input=move |e| text.set(value(&e))/></label>
                <div class="chips">{[(Sort::Any, ALL), (Sort::Pictures, S_PICTURES), (Sort::Documents, S_DOCUMENTS), (Sort::Sheets, S_SHEETS), (Sort::Other, S_OTHER)].map(|(s, t)| view! { <button class="pill" class:on=move || sort.get() == s on:click=move |_| sort.set(s)>{move || c.t(t)}</button> }).collect_view()}</div>
            </div>
            <div class="grid">
                <For each=move || all.get() key=|a| a.file.id let:a>
                    <div class="card">
                        <File f=a.file.clone()/>
                        <button class="from" title=move || c.t(GO_TO_EMAIL) on:click=move |_| { c.visit(|q| *q = Query { place: Place::Everywhere, profile: q.profile, ..Default::default() }); c.read(a.thread) }>
                            <b dir="auto">{a.from.clone()}</b><span dir="auto">{a.subject.clone()}</span><time>{move || when(a.date, c.lang.get())}</time>
                        </button>
                    </div>
                </For>
            </div>
            <Show when=move || more.get()><button class="center" on:click=move |_| get(all.with_untracked(|a| a.len()))>{move || c.t(MORE)}</button></Show>
            <Show when=move || loaded.get() && all.with(|a| a.is_empty())><div class="empty"><Mark/><b>{move || if text.with(|t| t.is_empty()) { c.t(FILES_EMPTY).to_string() } else { c.fill(NOT_FOUND, &text.get()) }}</b></div></Show>
        </section>
    }
}
