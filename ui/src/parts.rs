//! Small pieces used everywhere.
use crate::api::*;
use foldwing_shared::text::*;
use leptos::prelude::*;

/// The mark: an envelope whose flap has unfolded into wings.
#[component]
pub fn Mark() -> impl IntoView {
    view! {
        <svg class="mark" viewBox="0 0 48 48" aria-hidden="true">
            <path class="m1" d="M2 9 24 27 11 31Z"/>
            <path class="m2" d="M46 9 24 27 37 31Z"/>
            <path class="m3" d="M11 31 24 27V43Z"/>
            <path class="m4" d="M37 31 24 27V43Z"/>
        </svg>
    }
}
#[component]
pub fn Icon(#[prop(into)] name: Signal<&'static str>) -> impl IntoView {
    let d = move || match name.get() {
        "inbox" => "M3 13h5l1.5 3h5L16 13h5M3 13l3-8h12l3 8v6H3z",
        "pin" => "M9 4h6l-1 6 4 3v2H6v-2l4-3zM12 15v6",
        "clock" => "M12 7v5l3 2M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18",
        "wait" => "M4 5h16v11H10l-5 4v-4H4zM9 10.5h.01M12 10.5h.01M15 10.5h.01",
        "sent" => "M3 11 21 3l-7 18-3-7zM11 14l10-11",
        "draft" => "M4 20h4L19 9l-4-4L4 16zM13 7l4 4",
        "out" => "M12 16V4M7 9l5-5 5 5M4 16v4h16v-4",
        "archive" => "M3 4h18v5H3zM5 9v11h14V9M10 13h4",
        "clip" => "m8 12 6.5-6.5a3 3 0 0 1 4.5 4L10 18.500a5 5 0 0 1-7-7L11.500 3",
        "junk" => "M8 3h8l5 5v8l-5 5H8l-5-5V8zM12 8v5M12 16h.01",
        "trash" => "M4 6h16M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7M14 10v7",
        "folder" => "M3 6h7l2 2h9v11H3z",
        "gear" => "M12 9a3 3 0 1 0 0 6 3 3 0 0 0 0-6M12 2v3M12 19v3M4.900 4.900 7 7M17 17l2.100 2.100M2 12h3M19 12h3M4.900 19.100 7 17M17 7l2.100-2.100",
        "search" => "M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14M16 16l5 5",
        "reply" => "M10 6 4 12l6 6M4 12h10a6 6 0 0 1 6 6v1",
        "all" => "M11 6 5 12l6 6M7 6 1.500 12 7 18M5 12h10a6 6 0 0 1 6 6v1",
        "forward" => "m14 6 6 6-6 6M20 12H10a6 6 0 0 0-6 6v1",
        "label" => "M3 4h9l9 9-8 8-10-9zM8 8.500h.01",
        "unread" => "M4 5h16v14H4zM4 6l8 7 8-7",
        "more" => "M5 12h.01M12 12h.01M19 12h.01",
        "x" => "M6 6l12 12M18 6 6 18",
        "back" => "m14 5-7 7 7 7",
        "down" => "m6 9 6 6 6-6",
        "check" => "m5 12 5 5 9-10",
        "plus" => "M12 5v14M5 12h14",
        "sync" => "M20 11a8 8 0 0 0-14-4L4 9M4 4v5h5M4 13a8 8 0 0 0 14 4l2-2M20 20v-5h-5",
        "shield" => "M12 3l8 3v6c0 5-3.500 8-8 9-4.500-1-8-4-8-9V6zM12 8v5M12 16h.01",
        "picture" => "M3 5h18v14H3zM3 16l5-5 4 4 3-3 6 5M15.500 9h.01",
        "file" => "M6 3h8l4 4v14H6zM14 3v4h4",
        "sheet" => "M4 4h16v16H4zM4 10h16M4 15h16M10 4v16",
        "person" => "M12 4a4 4 0 1 0 0 8 4 4 0 0 0 0-8M4 21c0-4 3.500-6 8-6s8 2 8 6",
        "news" => "M4 4h13v16H6a2 2 0 0 1-2-2zM17 9h3v9a2 2 0 0 1-2 2M7 8h7M7 12h7M7 16h4",
        "receipt" => "M5 3h14v18l-3-2-2 2-2-2-2 2-2-2-3 2zM9 8h6M9 12h6",
        "bell" => "M6 16V11a6 6 0 0 1 12 0v5l2 2H4zM10 21h4",
        "bold" => "M7 4h6a4 4 0 0 1 0 8H7zM7 12h7a4 4 0 0 1 0 8H7z",
        "italic" => "M10 4h8M6 20h8M14 4l-4 16",
        "under" => "M7 4v7a5 5 0 0 0 10 0V4M5 20h14",
        "list" => "M9 6h11M9 12h11M9 18h11M4.500 6h.01M4.500 12h.01M4.500 18h.01",
        "numbers" => "M10 6h10M10 12h10M10 18h10M4 4h1v4M4 16h2v2H4v2h2",
        "quote" => "M5 5v14M10 7h10M10 12h10M10 17h6",
        "link" => "M10 14a4 4 0 0 0 6 0l3-3a4 4 0 0 0-6-6l-1 1M14 10a4 4 0 0 0-6 0l-3 3a4 4 0 0 0 6 6l1-1",
        "clear" => "M5 5h12M11 5 8 19M14 14l6 6M20 14l-6 6",
        "page" => "M4 4h16v16H4zM8 9h8M8 13h5",
        "print" => "M7 8V3h10v5M5 8h14v8H5zM8 13h8v8H8z",
        "filter" => "M4 6h16M7 12h10M10 18h4",
        "menu" => "M4 6h16M4 12h16M4 18h16",
        "globe" => "M12 3a9 9 0 1 0 0 18 9 9 0 0 0 0-18M3 12h18M12 3c3 3 3 15 0 18M12 3c-3 3-3 15 0 18",
        _ => "",
    };
    let flip = move || matches!(name.get(), "back" | "reply" | "all" | "forward" | "sent" | "list" | "quote");
    view! { <svg class="icon" class:flip=flip viewBox="0 0 24 24" aria-hidden="true"><path d=d/></svg> }
}
/// A round button with a picture. Its name shows on hover.
#[component]
pub fn Tool(icon: &'static str, label: Tx, #[prop(into)] on: Callback<()>, #[prop(into, optional)] lit: Signal<bool>) -> impl IntoView {
    let c = ctx();
    view! {
        <button type="button" class="tool" class:lit=lit title=move || c.t(label) aria-label=move || c.t(label) on:mousedown=|e| e.prevent_default() on:click=move |_| on.run(())>
            <Icon name=icon/>
        </button>
    }
}
/// A button that opens a list of choices. It closes after any click inside, unless the choice stops that.
#[component]
pub fn Menu(icon: &'static str, label: Tx, #[prop(optional)] text: bool, #[prop(optional)] up: bool, children: ChildrenFn) -> impl IntoView {
    let c = ctx();
    let open = RwSignal::new(false);
    view! {
        <div class="menu" class:up=up>
            <button type="button" class:tool=!text class:lit=open title=move || c.t(label) aria-label=move || c.t(label) aria-expanded=move || open.get().to_string() on:click=move |_| open.update(|o| *o = !*o)>
                <Icon name=icon/>
                {text.then(|| view! { <span>{move || c.t(label)}</span> })}
            </button>
            <Show when=move || open.get()>
                <div class="veil" on:click=move |_| open.set(false)></div>
                <div class="sheet" on:click=move |_| open.set(false) on:keydown=move |e| if e.key() == "Escape" { e.stop_propagation(); open.set(false) }>{children()}</div>
            </Show>
        </div>
    }
}
/// A list of times for snoozing and sending later.
#[component]
pub fn Times(#[prop(into)] on: Callback<i64>) -> impl IntoView {
    let c = ctx();
    let hour = js_sys::Date::new_0().get_hours();
    let item = move |t: Tx, n: Option<u32>, at: i64| {
        view! {
            <button class="choice" on:click=move |_| on.run(at)>
                <span>{move || n.map_or(c.t(t).to_string(), |n| c.fill(t, &n.to_string()))}</span>
                <small>{move || when_later(at, c.lang.get())}</small>
            </button>
        }
    };
    view! {
        {(hour < 19).then(|| item(LATER_TODAY, None, at_hour(0, hour + 3)))}
        {item(TOMORROW, None, at_hour(1, 8))}
        {item(IN_DAYS, Some(3), at_hour(3, 8))}
        {item(NEXT_WEEK, None, at_hour(7, 8))}
        <label class="choice" on:click=|e| e.stop_propagation()>
            <span>{move || c.t(PICK_TIME)}</span>
            <input type="datetime-local" on:change=move |e| {
                let d = js_sys::Date::new(&value(&e).into());
                let at = d.get_time() / 1000.;
                if at.is_finite() && at as i64 > now() { on.run(at as i64) }
            }/>
        </label>
    }
}
pub fn when_later(at: i64, l: Lang) -> String {
    full(at, l)
}
thread_local! {
    /// Pictures that do not exist, and when that turned out.
    static NONE: std::cell::RefCell<std::collections::HashMap<String, i64>> = Default::default();
}
/// Looks for all pictures again.
pub fn look_again() {
    NONE.with_borrow_mut(|n| n.clear())
}
/// A colored circle with the first letter, or the picture at this path of the engine.
#[component]
pub fn Face(name: String, #[prop(optional_no_strip)] of: Option<String>) -> impl IntoView {
    let hue = name.bytes().fold(7u32, |h, b| h.wrapping_mul(31).wrapping_add(b as u32)) % 6;
    let first = name.chars().find(|c| c.is_alphanumeric()).unwrap_or('@').to_uppercase().to_string();
    // The letter stays until the picture is here, and for everybody without one.
    let here = RwSignal::new(false);
    let none = RwSignal::new(of.as_ref().is_none_or(|p| NONE.with_borrow(|n| n.get(p).is_some_and(|t| now() - t < 300))));
    let path = StoredValue::new(of.unwrap_or_default());
    let away = move || {
        NONE.with_borrow_mut(|n| n.insert(path.get_value(), now()));
        none.set(true)
    };
    view! {
        <span class="face" class:here=here data-hue=hue aria-hidden="true">{first}
            <Show when=move || !none.get()>
                <img src=format!("{}{}", pictures(), path.get_value()) alt="" on:error=move |_| away() on:load=move |e| {
                    // The tiny signs of old websites would only be a blur.
                    let w = event_target::<web_sys::HtmlImageElement>(&e).natural_width();
                    if (1..32).contains(&w) { away() } else { here.set(true) }
                }/>
            </Show>
        </span>
    }
}
#[component]
pub fn Switch(label: Tx, #[prop(optional)] more: Option<Tx>, #[prop(into)] on: Signal<bool>, #[prop(into)] set: Callback<bool>) -> impl IntoView {
    let c = ctx();
    view! {
        <label class="line">
            <span class="words"><b>{move || c.t(label)}</b>{more.map(|m| view! { <small>{move || c.t(m)}</small> })}</span>
            <input type="checkbox" role="switch" prop:checked=on on:change=move |e| set.run(event_target_checked(&e))/>
        </label>
    }
}
#[component]
pub fn Dialog(title: Signal<String>, #[prop(into)] close: Callback<()>, children: Children) -> impl IntoView {
    let c = ctx();
    view! {
        <div class="shade" on:mousedown=move |_| close.run(())>
            <div class="dialog" role="dialog" aria-modal="true" aria-label=title on:mousedown=|e| e.stop_propagation() on:keydown=move |e| if e.key() == "Escape" { e.stop_propagation(); close.run(()) }>
                <header><h2>{title}</h2><button type="button" class="tool" aria-label=move || c.t(CLOSE) on:click=move |_| close.run(())><Icon name="x"/></button></header>
                {children()}
            </div>
        </div>
    }
}
