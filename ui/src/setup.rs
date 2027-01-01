//! Adding an address.
use crate::{api::*, parts::*};
use foldwing_shared::{text::*, *};
use leptos::prelude::*;

#[derive(Clone, PartialEq)]
enum Step {
    Address,
    SignIn,
    Password,
}
#[component]
pub fn Setup(#[prop(optional)] first: bool, #[prop(into)] done: Callback<()>) -> impl IntoView {
    let c = ctx();
    let email = RwSignal::new(String::new());
    let name = RwSignal::new(c.start.with_untracked(|s| s.accounts.first().map(|a| a.name.clone()).unwrap_or_default()));
    let password = RwSignal::new(String::new());
    let found = RwSignal::new(Found::default());
    let step = RwSignal::new(Step::Address);
    let busy = RwSignal::new(false);
    let servers = RwSignal::new(false);
    let trouble = RwSignal::new(String::new());
    let profile = RwSignal::new(c.query.with_untracked(|q| q.profile).unwrap_or_else(|| c.start.with_untracked(|s| s.profiles.first().map_or(0, |p| p.id))));
    let finish = move |r: Result<i64, String>| {
        busy.set(false);
        match r {
            Ok(_) => spawn(async move {
                password.set(String::new());
                c.refresh().await;
                c.changed.update(|n| *n += 1);
                done.run(());
            }),
            Err(e) if e == "cancelled" => {}
            Err(e) => {
                // Wrong servers are the likeliest reason here.
                if matches!(e.as_str(), "offline" | "smtp-offline" | "certificate" | "not-safe") {
                    servers.set(true);
                }
                trouble.set(e);
            }
        }
    };
    let look = move || {
        busy.set(true);
        trouble.set(String::new());
        spawn(async move {
            match ask::<Found>(Ask::Discover(email.get_untracked())).await {
                Ok(f) => {
                    servers.set(f.guess);
                    step.set(if f.kind == Kind::Password { Step::Password } else { Step::SignIn });
                    found.set(f);
                }
                Err(e) => trouble.set(e),
            }
            busy.set(false);
        });
    };
    let sign_in = move || {
        busy.set(true);
        trouble.set(String::new());
        spawn(async move { finish(ask(Ask::AddSignIn { kind: found.get_untracked().kind, email: email.get_untracked().trim().into(), profile: profile.get_untracked() }).await) });
    };
    let enter = move || {
        busy.set(true);
        trouble.set(String::new());
        let f = found.get_untracked();
        let account = Account { profile: profile.get_untracked(), email: email.get_untracked().trim().into(), name: name.get_untracked().trim().into(), user: f.user, imap: f.imap, smtp: f.smtp, ..Default::default() };
        spawn(async move { finish(ask(Ask::AddPassword { account, password: password.get_untracked() }).await) });
    };
    let ready = move || c.start.with(|s| match found.with(|f| f.kind) { Kind::Google => s.signin[0], Kind::Microsoft => s.signin[1], _ => true });
    let google = move || found.with(|f| f.kind == Kind::Google);
    let server = move |label: Tx, get: fn(&mut Found) -> &mut Server| {
        let read = move || found.with(|f| get(&mut f.clone()).clone());
        view! {
            <fieldset><legend>{move || c.t(label)}</legend>
                <div class="server">
                    <input dir="ltr" spellcheck="false" prop:value=move || read().host on:input=move |e| { let v = value(&e); found.update(|f| get(f).host = v.trim().into()) }/>
                    <input type="number" aria-label=move || c.t(PORT) prop:value=move || read().port.to_string() on:input=move |e| if let Ok(p) = value(&e).parse() { found.update(|f| get(f).port = p) }/>
                    <select on:change=move |e| { let s = if value(&e) == "s" { Security::StartTls } else { Security::Tls }; found.update(|f| get(f).security = s) }>
                        <option value="t" selected=move || read().security == Security::Tls>"SSL/TLS"</option>
                        <option value="s" selected=move || read().security == Security::StartTls>"STARTTLS"</option>
                    </select>
                </div>
            </fieldset>
        }
    };
    view! {
        <form class="setup" on:submit=move |e| { e.prevent_default(); if !busy.get_untracked() { match step.get_untracked() { Step::Address => look(), Step::SignIn => sign_in(), Step::Password => enter() } } }>
            {first.then(|| view! { <Mark/><h1>{move || c.t(WELCOME)}</h1><p class="soft">{move || c.t(WELCOME_MORE)}</p> })}
            <label class="field"><span>{move || c.t(EMAIL)}</span>
                <input type="email" dir="ltr" autocomplete="email" required autofocus prop:value=email on:input=move |e| { email.set(value(&e)); step.set(Step::Address); trouble.set(String::new()) }/>
            </label>
            <Show when=move || step.get() != Step::Address>
                <label class="field"><span>{move || c.t(PROFILE)}</span>
                    <select on:change=move |e| if let Ok(p) = value(&e).parse() { profile.set(p) }>{move || c.start.with(|s| s.profiles.clone()).into_iter().map(|p| view! { <option value=p.id selected=move || profile.get() == p.id>{c.profile_name(&p)}</option> }).collect_view()}</select>
                </label>
            </Show>
            <Show when=move || step.get() == Step::SignIn>
                <Show when=ready fallback=move || view! { <p class="note bad"><Icon name="shield"/><span>{move || c.t(E_REGISTRATION)}</span></p> }>
                    <button class="primary wide" disabled=busy>{move || c.t(if google() { SIGN_IN_GOOGLE } else { SIGN_IN_MICROSOFT })}</button>
                    <p class="soft small">{move || c.t(SIGN_IN_WHERE)}</p>
                </Show>
                <Show when=google><button type="button" class="quiet" disabled=busy on:click=move |_| step.set(Step::Password)>{move || c.t(USE_PASSWORD)}</button></Show>
            </Show>
            <Show when=move || step.get() == Step::Password>
                <label class="field"><span>{move || c.t(YOUR_NAME)}</span><input dir="auto" autocomplete="name" prop:value=name on:input=move |e| name.set(value(&e))/></label>
                <Show when=move || found.with(|f| !f.help.is_empty())>
                    <p class="note"><Icon name="shield"/><span>{move || c.t(APP_PASSWORD_WHY)}</span><button type="button" on:click=move |_| c.link(found.with_untracked(|f| f.help.clone()))>{move || c.t(CREATE_IT)}</button></p>
                </Show>
                <label class="field"><span>{move || c.t(if found.with(|f| f.help.is_empty()) { PASSWORD } else { APP_PASSWORD })}</span>
                    <input type="password" dir="ltr" autocomplete="off" required prop:value=password on:input=move |e| password.set(value(&e))/><small>{move || c.t(KEPT_SAFE)}</small>
                </label>
                <button type="button" class="quiet" aria-expanded=move || servers.get().to_string() on:click=move |_| servers.update(|s| *s = !*s)>{move || c.t(SERVERS)}</button>
                <Show when=move || servers.get()>
                    <Show when=move || found.with(|f| f.guess)><p class="soft small">{move || c.t(SERVERS_GUESS)}</p></Show>
                    {server(INCOMING, |f| &mut f.imap)}
                    {server(OUTGOING, |f| &mut f.smtp)}
                    <label class="field"><span>{move || c.t(USER)}</span><input dir="ltr" spellcheck="false" prop:value=move || found.with(|f| f.user.clone()) on:input=move |e| { let v = value(&e); found.update(|f| f.user = v) }/></label>
                </Show>
                <button class="primary wide" disabled=busy>{move || c.t(CONTINUE)}</button>
            </Show>
            <Show when=move || !trouble.with(|t| t.is_empty())><p class="note bad" role="alert"><Icon name="shield"/><span>{move || trouble.with(|t| error(t, c.lang.get()))}</span></p></Show>
            <Show when=move || step.get() == Step::Address><button class="primary wide" disabled=busy>{move || c.t(CONTINUE)}</button></Show>
            <Show when=move || busy.get()>
                <p class="wait"><i class="spin"></i>{move || match step.get() { Step::SignIn => c.t(WAITING_BROWSER), _ => c.t(LOOKING) }}
                    <Show when=move || step.get() == Step::SignIn><button type="button" class="quiet" on:click=move |_| spawn(async move { let _ = ask::<()>(Ask::CancelSignIn).await; })>{move || c.t(CANCEL)}</button></Show></p>
            </Show>
        </form>
    }
}
