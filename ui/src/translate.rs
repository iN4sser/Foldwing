//! Translating an open email. The translator runs inside the window, and the email stays on this computer.
use crate::{api::*, parts::*};
use foldwing_shared::{text::*, *};
use leptos::prelude::*;
use std::{cell::RefCell, collections::HashMap};
use wasm_bindgen::{JsCast, prelude::*};
use web_sys::{Element, Node};

/// An email in another language: the pieces it was made of, and what became of them. The first is the subject.
#[derive(Clone, PartialEq)]
pub struct Turned {
    from: Lang,
    to: Lang,
    pieces: Vec<String>,
    pub texts: Vec<String>,
}
thread_local! {
    static KNOWN: RefCell<HashMap<i64, Turned>> = RefCell::default();
    static WORKER: RefCell<Option<Translator>> = const { RefCell::new(None) };
}
/// Translations are kept until the app closes, as the page of an email is often drawn again.
pub fn known(id: i64) -> Option<Turned> {
    KNOWN.with_borrow(|k| k.get(&id).cloned())
}
fn keep(id: i64, t: Option<Turned>) {
    KNOWN.with_borrow_mut(|k| {
        if k.len() > 60 {
            k.clear();
        }
        match t {
            Some(t) => k.insert(id, t),
            None => k.remove(&id),
        }
    });
}

const BLOCKS: &str = "address,article,aside,blockquote,br,caption,center,dd,details,div,dl,dt,fieldset,figure,footer,form,h1,h2,h3,h4,h5,h6,header,hr,li,main,nav,ol,p,pre,section,table,tbody,td,tfoot,th,thead,tr,ul";
/// Text that belongs together, such as a paragraph with its links and bold words.
struct Piece {
    nodes: Vec<Node>,
    /// The elements inside. In the text for the translator they are only numbers.
    kept: Vec<Element>,
    text: String,
}
fn pieces(e: &Element, all: &mut Vec<Piece>) {
    let mut run: Vec<Node> = vec![];
    // The length and the last letter of the line so far.
    let mut line = String::new();
    let inside = e.child_nodes();
    for i in 0..inside.length() {
        let Some(n) = inside.item(i) else { continue };
        if let Some(c) = n.dyn_ref::<Element>() {
            let tag = c.tag_name().to_lowercase();
            if tag == "br" {
                let next = inside.item(i + 1).and_then(|n| n.text_content()).unwrap_or_default();
                // Some programs break long lines in the middle of a sentence.
                let wrapped = line.trim().chars().count() > 54 && !line.trim_end().ends_with(['.', '!', '?', ':', ';', '؟']) && next.trim_start().starts_with(|c: char| c.is_alphanumeric());
                line.clear();
                if wrapped {
                    run.push(n);
                } else {
                    finish(&mut run, all);
                }
                continue;
            }
            if c.matches(BLOCKS).unwrap_or(false) || c.query_selector(BLOCKS).ok().flatten().is_some() {
                finish(&mut run, all);
                line.clear();
                pieces(c, all);
                continue;
            }
        }
        line.push_str(&n.text_content().unwrap_or_default());
        run.push(n);
    }
    finish(&mut run, all);
}
fn finish(run: &mut Vec<Node>, all: &mut Vec<Piece>) {
    let mut p = Piece { nodes: std::mem::take(run), kept: vec![], text: String::new() };
    let letters: String = p.nodes.iter().filter(|n| !closed(n)).filter_map(|n| n.text_content()).collect();
    if letters.chars().filter(|c| c.is_alphabetic()).count() < 2 {
        return;
    }
    for n in &p.nodes {
        write(n, &mut p.kept, &mut p.text);
    }
    all.push(p);
}
/// Pictures, codes and bare addresses stay as they are.
fn closed(n: &Node) -> bool {
    let Some(e) = n.dyn_ref::<Element>() else { return false };
    let t = e.text_content().unwrap_or_default();
    let t = t.trim();
    t.is_empty() || e.matches("code,style,svg,img").unwrap_or(false) || !t.contains(char::is_whitespace) && (t.contains("://") || t.contains('@') || t.starts_with("www."))
}
fn write(n: &Node, kept: &mut Vec<Element>, out: &mut String) {
    let Some(e) = n.dyn_ref::<Element>() else {
        if n.node_type() == Node::TEXT_NODE {
            let t = n.text_content().unwrap_or_default();
            let (start, end) = (t.starts_with(char::is_whitespace), t.ends_with(char::is_whitespace));
            let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
            let gap = |on: bool| if on { " " } else { "" };
            out.push_str(&format!("{}{}{}", gap(start), safe(&t), gap(end && !t.is_empty())));
        }
        return;
    };
    if e.tag_name().eq_ignore_ascii_case("br") {
        return out.push(' ');
    }
    let id = kept.len();
    kept.push(e.clone());
    if closed(n) {
        return out.push_str(&format!("<img id=\"{id}\">"));
    }
    out.push_str(&format!("<b id=\"{id}\">"));
    let inside = e.child_nodes();
    for i in 0..inside.length() {
        if let Some(n) = inside.item(i) {
            write(&n, kept, out);
        }
    }
    out.push_str("</b>");
}
fn safe(t: &str) -> String {
    t.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}
/// Builds the nodes for a translated piece. Only its words are new: every element is a copy of one the email had.
fn build(from: &Node, kept: &[Element], used: &mut Vec<usize>) -> Vec<Node> {
    let list = from.child_nodes();
    (0..list.length())
        .filter_map(|i| list.item(i))
        .flat_map(|n| {
            let Some(e) = n.dyn_ref::<Element>() else {
                return document().create_text_node(&n.text_content().unwrap_or_default()).dyn_into().into_iter().collect::<Vec<Node>>();
            };
            let inside = build(&n, kept, used);
            let Some((id, old)) = e.id().parse::<usize>().ok().and_then(|i| Some((i, kept.get(i)?))) else { return inside };
            if closed(old) {
                if used.contains(&id) {
                    return inside;
                }
                used.push(id);
                return old.clone_node_with_deep(true).ok().into_iter().chain(inside).collect();
            }
            used.push(id);
            let Ok(new) = old.clone_node_with_deep(false) else { return inside };
            for n in inside {
                let _ = new.append_child(&n);
            }
            vec![new]
        })
        .collect()
}
impl Turned {
    /// Puts the translation into the email as it is shown.
    pub fn put(&self, letter: &Element) {
        let mut all = vec![];
        pieces(letter, &mut all);
        // The email itself has changed since, for example because its pictures are shown now.
        if all.len() + 1 != self.pieces.len() || all.iter().zip(&self.pieces[1..]).any(|(a, b)| a.text != *b) {
            return;
        }
        let Ok(reader) = web_sys::DomParser::new() else { return };
        let way = if self.to == Lang::Ar { "rtl" } else { "ltr" };
        let turn = (self.to == Lang::Ar) != (self.from == Lang::Ar);
        let _ = letter.set_attribute("dir", way);
        if turn && let Ok(set) = letter.query_selector_all("[dir]") {
            for e in (0..set.length()).filter_map(|i| set.item(i)).filter_map(|n| n.dyn_into::<Element>().ok()) {
                let _ = e.set_attribute("dir", way);
            }
        }
        for (p, text) in all.iter().zip(&self.texts[1..]) {
            let Some(body) = reader.parse_from_string(text, web_sys::SupportedType::TextHtml).ok().and_then(|d| d.query_selector("body").ok().flatten()) else { continue };
            let Some(parent) = p.nodes.first().and_then(|n| n.parent_element()) else { continue };
            let mut used = vec![];
            let mut new = build(&body, &p.kept, &mut used);
            new.extend(p.kept.iter().enumerate().filter(|(i, e)| closed(e) && !used.contains(i)).filter_map(|(_, e)| e.clone_node_with_deep(true).ok()));
            for n in new {
                let _ = parent.insert_before(&n, p.nodes.first());
            }
            for n in &p.nodes {
                let _ = parent.remove_child(n);
            }
            if turn {
                straighten(&parent, way);
            }
        }
    }
}
/// A sender who fixed the left side meant the side where reading starts.
fn straighten(e: &Element, way: &str) {
    let (Ok(Some(s)), Some(h)) = (window().get_computed_style(e), e.dyn_ref::<web_sys::HtmlElement>()) else { return };
    let get = |n: &str| s.get_property_value(n).unwrap_or_default();
    if get("direction") != way {
        let _ = h.style().set_property_with_priority("direction", way, "important");
    }
    let wrong = if way == "rtl" { "left" } else { "right" };
    if get("text-align").ends_with(wrong) {
        let _ = h.style().set_property_with_priority("text-align", "start", "important");
    }
}

struct Translator {
    worker: web_sys::Worker,
    waiting: std::rc::Rc<RefCell<HashMap<u32, (js_sys::Function, js_sys::Function)>>>,
    next: u32,
    loaded: Vec<String>,
    _hear: Closure<dyn FnMut(web_sys::MessageEvent)>,
    _fail: Closure<dyn FnMut(web_sys::Event)>,
}
impl Translator {
    fn start() -> Result<Self, JsValue> {
        let worker = web_sys::Worker::new("translate/worker.js")?;
        let waiting: std::rc::Rc<RefCell<HashMap<u32, (js_sys::Function, js_sys::Function)>>> = Default::default();
        let (w, all) = (waiting.clone(), waiting.clone());
        let get = |o: &JsValue, k: &str| js_sys::Reflect::get(o, &k.into()).unwrap_or_default();
        let hear = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |e: web_sys::MessageEvent| {
            let d = e.data();
            let Some((yes, no)) = get(&d, "id").as_f64().and_then(|i| w.borrow_mut().remove(&(i as u32))) else { return };
            let (bad, texts) = (get(&d, "error"), get(&d, "texts"));
            let _ = if bad.is_undefined() { yes.call1(&JsValue::NULL, &texts) } else { no.call1(&JsValue::NULL, &bad) };
        });
        let fail = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
            for (_, (_, no)) in all.borrow_mut().drain() {
                let _ = no.call0(&JsValue::NULL);
            }
        });
        worker.set_onmessage(Some(hear.as_ref().unchecked_ref()));
        worker.set_onerror(Some(fail.as_ref().unchecked_ref()));
        Ok(Translator { worker, waiting, next: 0, loaded: vec![], _hear: hear, _fail: fail })
    }
    fn send(&mut self, what: &[(&str, JsValue)]) -> js_sys::Promise {
        self.next += 1;
        let m = js_sys::Object::new();
        let _ = js_sys::Reflect::set(&m, &"id".into(), &self.next.into());
        for (k, v) in what {
            let _ = js_sys::Reflect::set(&m, &(*k).into(), v);
        }
        let p = js_sys::Promise::new(&mut |yes, no| {
            self.waiting.borrow_mut().insert(self.next, (yes, no));
        });
        let _ = self.worker.post_message(&m);
        p
    }
}
async fn send(what: &[(&str, JsValue)]) -> Result<JsValue, String> {
    let p = WORKER.with_borrow_mut(|w| {
        if w.is_none() {
            *w = Translator::start().ok();
        }
        w.as_mut().map(|w| w.send(what))
    });
    let r = match p {
        Some(p) => wasm_bindgen_futures::JsFuture::from(p).await,
        None => Err("no worker".into()),
    };
    r.map_err(|e| {
        leptos::logging::error!("translator: {e:?}");
        stop();
        "translate".into()
    })
}
/// The translator takes a few hundred megabytes of memory, so it leaves when it isn't needed.
fn stop() {
    WORKER.with_borrow_mut(|w| {
        if let Some(w) = w.take() {
            w.worker.terminate();
        }
    });
}
fn strings(v: &[String]) -> JsValue {
    v.iter().map(|s| JsValue::from_str(s)).collect::<js_sys::Array>().into()
}
/// Between two languages other than English, the way leads through English.
fn pairs(from: Lang, to: Lang) -> Vec<String> {
    let p = |a: Lang, b: Lang| format!("{}-{}", a.code(), b.code());
    if from == Lang::En || to == Lang::En { vec![p(from, to)] } else { vec![p(from, Lang::En), p(Lang::En, to)] }
}
async fn turn(l: StoredValue<Letter>, from: Lang, to: Lang) -> Result<Turned, String> {
    let pairs = pairs(from, to);
    let loaded = || WORKER.with_borrow(|w| w.as_ref().map(|w| w.loaded.clone()).unwrap_or_default());
    if loaded().len() > 3 {
        stop();
    }
    for pair in &pairs {
        if loaded().contains(pair) {
            continue;
        }
        let load = js_sys::Array::of1(&pair.as_str().into());
        for part in ["model", "words", "vocab"] {
            load.push(&raw("language", serde_json::json!({ "pair": pair, "part": part })).await?);
        }
        send(&[("load", load.into())]).await?;
        WORKER.with_borrow_mut(|w| if let Some(w) = w { w.loaded.push(pair.clone()) });
    }
    let page = document().create_element("div").map_err(|_| "translate")?;
    let subject = l.with_value(|l| {
        // A page apart loads no pictures.
        page.set_inner_html(&l.html.replace(" src=\"", " data-src=\""));
        let s = l.subject.trim();
        // The small words in front, such as Re: and Fwd:, are said anew for every answer.
        let mut rest = s;
        while let Some((_, b)) = rest.split_once([':', '：']).filter(|(a, _)| a.trim().chars().count() <= 4) {
            rest = b.trim();
        }
        safe(rest)
    });
    let mut all = vec![];
    pieces(&page, &mut all);
    let all: Vec<String> = std::iter::once(subject).chain(all.into_iter().map(|p| p.text)).collect();
    let mut texts = vec![];
    for some in all.chunks(12) {
        let r = send(&[("pairs", strings(&pairs)), ("texts", strings(some))]).await?;
        texts.extend(js_sys::Array::from(&r).iter().map(|t| t.as_string().unwrap_or_default()));
    }
    let used = WORKER.with_borrow(|w| w.as_ref().map(|w| w.next));
    spawn(async move {
        wait(240_000).await;
        if used == WORKER.with_borrow(|w| w.as_ref().map(|w| w.next)) {
            stop();
        }
    });
    if texts.len() != all.len() {
        return Err("translate".into());
    }
    // The subject is shown as plain text.
    texts[0] = texts[0].replace("&lt;", "<").replace("&gt;", ">").replace("&amp;", "&");
    Ok(Turned { from, to, pieces: all, texts })
}

fn lang(code: &str) -> Option<Lang> {
    Lang::ALL.into_iter().find(|l| l.code() == code)
}
/// The line above an email for reading it in another language.
#[component]
pub fn Speech(l: StoredValue<Letter>, turned: RwSignal<Option<Turned>>) -> impl IntoView {
    let c = ctx();
    let id = l.with_value(|l| l.id);
    let had = turned.get_untracked();
    let from = RwSignal::new(had.as_ref().map(|t| t.from).or(l.with_value(|l| lang(&l.lang))));
    let to = RwSignal::new(had.map(|t| t.to));
    let (choose, busy) = (RwSignal::new(false), RwSignal::new(false));
    let need: RwSignal<Option<u64>> = RwSignal::new(None);
    let go = move |agreed: bool| {
        let (Some(a), Some(b)) = (from.get_untracked(), to.get_untracked()) else { return choose.set(true) };
        if a == b {
            turned.set(None);
            return choose.set(true);
        }
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        spawn(async move {
            let r = async {
                let bytes: u64 = ask(Ask::Languages(pairs(a, b))).await?;
                if bytes > 0 && !agreed {
                    need.set(Some(bytes));
                    return Ok(None);
                }
                if bytes > 0 {
                    ask::<()>(Ask::Learn(pairs(a, b))).await?;
                }
                c.learning.set(None);
                turn(l, a, b).await.map(Some)
            }
            .await;
            c.learning.set(None);
            busy.set(false);
            match r {
                Ok(Some(t)) => {
                    keep(id, Some(t.clone()));
                    turned.set(Some(t));
                    choose.set(false);
                }
                Ok(None) => {}
                Err(e) => c.fail(&e),
            }
        });
    };
    let first = move |_| {
        let s = c.settings_now();
        let app = c.lang.get_untracked();
        let target = lang(&s.translate_to).unwrap_or(app);
        // An email in the language of the last translation goes into the app's own, if that is another.
        let target = if from.get_untracked() == Some(target) { app } else { target };
        to.set(Some(target).filter(|t| from.get_untracked() != Some(*t)));
        if from.get_untracked().is_none() {
            c.fail("tongue");
        }
        go(false)
    };
    let pick = move |label: Tx, now: RwSignal<Option<Lang>>, other: RwSignal<Option<Lang>>, mine: bool| {
        view! {
            <label><Show when=move || turned.with(Option::is_none)><span>{move || c.t(label)}</span>" "</Show>
                <select aria-label=move || c.t(label) prop:value=move || now.get().map(Lang::code).unwrap_or_default() on:change=move |e| {
                    now.set(lang(&value(&e)));
                    if mine && let Some(l) = now.get_untracked() {
                        c.change(|s| s.translate_to = l.code().into());
                    }
                    if other.get_untracked().is_some() { go(false) }
                }>
                    <option value="" disabled=true selected=move || now.get().is_none()>"…"</option>
                    {Lang::ALL.map(|l| view! { <option value=l.code() selected=move || now.get() == Some(l) disabled=move || other.get() == Some(l)>{l.name()}</option> }).collect_view()}
                </select>
            </label>
        }
    };
    view! {
        {move || if busy.get() {
            view! { <i class="spin"></i><span role="status">{move || match c.learning.get() { Some(p) => c.fill(LEARNING, &((p * 100.) as u32).to_string()), None => c.t(TRANSLATING).into() }}</span> }.into_any()
        } else if turned.with(Option::is_some) || choose.get() {
            view! {
                <Show when=move || turned.with(Option::is_some)><span>{move || c.t(TRANSLATED)}</span></Show>
                {pick(TRANSLATE_FROM, from, to, false)}
                <Show when=move || turned.with(Option::is_some)><span class="way" aria-hidden="true">"→"</span></Show>
                {pick(TRANSLATE_TO, to, from, true)}
                <button class="quiet" on:click=move |_| { keep(id, None); turned.set(None); choose.set(false); from.set(l.with_value(|l| lang(&l.lang))) }>{move || c.t(SHOW_ORIGINAL)}</button>
            }.into_any()
        } else {
            view! { <button class="quiet" on:click=first><Icon name="globe"/>{move || c.t(TRANSLATE)}</button> }.into_any()
        }}
        {move || need.get().map(|b| view! {
            <Dialog title=Signal::derive(move || c.t(LEARN_TITLE).into()) close=move |_| need.set(None)>
                <p>{move || c.fill(LEARN_MORE, &size(b))}</p>
                <div class="buttons"><button on:click=move |_| need.set(None)>{move || c.t(CANCEL)}</button><button class="primary" on:click=move |_| { need.set(None); go(true) }>{move || c.t(LEARN_NOW)}</button></div>
            </Dialog>
        })}
    }
}
