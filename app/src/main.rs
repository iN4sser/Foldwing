#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
//! The desktop app: connects the interface to the engine and the system.
mod update;
#[cfg(windows)]
mod toast;

use foldwing_engine::{Engine, vault};
use foldwing_shared::*;
use serde_json::Value;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tauri::{AppHandle, DragDropEvent, Emitter, Manager, State, WindowEvent, menu::{Menu, MenuItem}, tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent}};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

type Core = Arc<Engine>;
/// A mail link that arrived before the interface was ready. None once it is.
struct Waiting(Mutex<Option<Vec<Draft>>>);

#[tauri::command]
async fn ask(core: State<'_, Core>, ask: Ask) -> Result<Value, String> {
    core.ask(ask).await
}
/// The files are large, so they travel as they are and not as text.
#[tauri::command]
async fn language(core: State<'_, Core>, pair: String, part: String) -> Result<tauri::ipc::Response, String> {
    core.language(&pair, &part).map(tauri::ipc::Response::new)
}
#[tauri::command]
fn ready(app: AppHandle, waiting: State<Waiting>) {
    for d in waiting.0.lock().unwrap().take().unwrap_or_default() {
        let _ = app.emit("mailto", d);
    }
}
/// Gives the system's title bar the same look as the page.
#[tauri::command]
fn dress(app: AppHandle, theme: String) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.set_theme(match theme.as_str() {
            "light" => Some(tauri::Theme::Light),
            "dark" => Some(tauri::Theme::Dark),
            _ => None,
        });
    }
}
#[tauri::command]
fn open_link(app: AppHandle, url: String) -> Result<(), String> {
    browse(&app, &url)
}
/// Only web pages and mail links. Anything else could start a program.
fn browse(app: &AppHandle, link: &str) -> Result<(), String> {
    let u = url::Url::parse(link).map_err(|_| "unknown")?;
    match u.scheme() {
        "mailto" => write_to(app, link),
        "http" | "https" => app.opener().open_url(u.as_str(), None::<&str>).map_err(|_| "unknown")?,
        _ => return Err("unknown".into()),
    }
    Ok(())
}
fn bare(name: &str) -> String {
    let s: String = name.chars().map(|c| if c.is_control() || "/\\:*?\"<>|\u{202e}\u{202d}\u{2066}\u{2067}".contains(c) { '_' } else { c }).collect();
    let s = s.trim().trim_matches('.').to_string();
    if s.is_empty() { "file".into() } else { s }
}
fn opened(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_cache_dir().ok().map(|d| d.join("opened"))
}
/// These only show something. Every other kind is saved instead of opened, because it could be a program.
const SHOWN: &[&str] = &["pdf", "txt", "md", "csv", "rtf", "doc", "docx", "odt", "xls", "xlsx", "ods", "ppt", "pptx", "odp", "pages", "numbers", "key", "epub", "png", "jpg", "jpeg", "gif", "webp", "bmp", "tif", "tiff", "heic", "avif", "mp3", "m4a", "wav", "ogg", "flac", "mp4", "mov", "webm", "mkv", "avi", "zip", "ics", "vcf", "eml", "json"];

#[tauri::command]
async fn open_file(app: AppHandle, core: State<'_, Core>, file: i64) -> Result<(), String> {
    let (name, data) = core.file(file)?;
    let name = bare(&name);
    let end = name.rsplit_once('.').map(|(_, e)| e.to_lowercase()).unwrap_or_default();
    if !SHOWN.contains(&end.as_str()) {
        return save(app, name, data).await.map(|_| ());
    }
    let dir = opened(&app).ok_or("no-write")?.join(file.to_string());
    let path = dir.join(name);
    std::fs::create_dir_all(&dir).and_then(|_| std::fs::write(&path, data)).map_err(|_| "no-write")?;
    app.opener().open_path(path.to_string_lossy(), None::<&str>).map_err(|_| "unknown".into())
}
#[tauri::command]
async fn save_file(app: AppHandle, core: State<'_, Core>, file: i64, name: String) -> Result<bool, String> {
    let (_, data) = core.file(file)?;
    save(app, bare(&name), data).await
}
async fn save(app: AppHandle, name: String, data: Vec<u8>) -> Result<bool, String> {
    let work = move || {
        let mut d = app.dialog().file().set_file_name(name);
        if let Ok(p) = app.path().download_dir() {
            d = d.set_directory(p);
        }
        if let Some(w) = app.get_webview_window("main") {
            d = d.set_parent(&w);
        }
        let Some(to) = d.blocking_save_file().and_then(|p| p.into_path().ok()) else { return Ok(false) };
        std::fs::write(to, data).map(|_| true).map_err(|_| "no-write".to_string())
    };
    tauri::async_runtime::spawn_blocking(work).await.map_err(|_| "unknown")?
}
fn uploads(paths: &[PathBuf]) -> Vec<Upload> {
    let one = |p: &PathBuf| {
        let m = std::fs::metadata(p).ok().filter(|m| m.is_file())?;
        Some(Upload { name: p.file_name()?.to_string_lossy().into(), path: p.to_string_lossy().into(), size: m.len(), file: None })
    };
    paths.iter().filter_map(one).collect()
}
#[tauri::command]
async fn pick_files(app: AppHandle) -> Result<Vec<Upload>, String> {
    let work = move || {
        let mut d = app.dialog().file();
        if let Some(w) = app.get_webview_window("main") {
            d = d.set_parent(&w);
        }
        uploads(&d.blocking_pick_files().unwrap_or_default().into_iter().filter_map(|p| p.into_path().ok()).collect::<Vec<_>>())
    };
    tauri::async_runtime::spawn_blocking(work).await.map_err(|_| "unknown".into())
}

/// Reads mailto:someone@example.com?subject=…
fn mailto(link: &str) -> Option<Draft> {
    let u = url::Url::parse(link).ok().filter(|u| u.scheme() == "mailto")?;
    let plain = |s: &str| percent_encoding::percent_decode_str(s).decode_utf8_lossy().into_owned();
    let people = |s: &str| s.split(',').map(|a| plain(a).trim().to_string()).filter(|a| a.contains('@')).map(|email| Person { name: String::new(), email }).collect::<Vec<_>>();
    let mut d = Draft { to: people(u.path()), ..Default::default() };
    for (k, v) in u.query().unwrap_or("").split('&').filter_map(|p| p.split_once('=')) {
        match k.to_lowercase().as_str() {
            "to" => d.to.extend(people(v)),
            "cc" => d.cc.extend(people(v)),
            "bcc" => d.bcc.extend(people(v)),
            "subject" => d.subject = plain(v).replace(['\r', '\n'], " "),
            // Files named in a link are never attached: a website must not choose them.
            "body" => d.html = plain(v).replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace("\r\n", "\n").replace('\n', "<br>"),
            _ => {}
        }
    }
    Some(d)
}
fn write_to(app: &AppHandle, link: &str) {
    let Some(d) = mailto(link) else { return };
    match &mut *app.state::<Waiting>().0.lock().unwrap() {
        Some(w) => w.push(d),
        None => _ = app.emit("mailto", d),
    }
}
fn show(app: &AppHandle) {
    #[cfg(target_os = "macos")]
    let _ = app.show();
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}
/// Shows what a notification looks like, or says why there is none.
#[tauri::command]
fn try_notification(app: AppHandle) -> Result<(), String> {
    let l = lang(&app);
    tell(&app, Note { title: "Foldwing".into(), text: text::N_TRY.get(l).into(), code: Some("482913".into()), unread: true, ..Default::default() })
}
fn lang(app: &AppHandle) -> text::Lang {
    text::Lang::choose(&app.state::<Core>().db().settings().lang, &sys_locale::get_locale().unwrap_or_default())
}
/// The buttons of a notification: what they do and what they say.
fn buttons(n: &Note, l: text::Lang) -> Vec<(&'static str, String)> {
    let mut b = vec![];
    if let Some(c) = &n.code {
        b.push(("copy", text::N_COPY.get(l).replace("{}", c)));
    }
    if n.unread {
        b.push(("read", text::MARK_READ.get(l).into()));
    }
    b.push(("ignore", text::N_IGNORE.get(l).into()));
    b
}
/// A click on a notification or on one of its buttons. The notification closes by itself.
fn answer(app: &AppHandle, n: &Note, what: &str) {
    match what {
        "copy" => {
            if let Some(c) = &n.code {
                let _ = app.clipboard().write_text(c);
            }
        }
        "read" if !n.threads.is_empty() => {
            let (core, app, threads) = (app.state::<Core>().inner().clone(), app.clone(), n.threads.clone());
            tauri::async_runtime::spawn(async move {
                let _ = core.ask(Ask::Act { threads, act: Act::Read(true) }).await;
                let _ = app.emit("engine", Event::Changed);
            });
        }
        "open" => {
            show(app);
            if let Some(t) = n.threads.first() {
                let _ = app.emit("show", t);
            }
        }
        _ => {}
    }
}
fn tell(app: &AppHandle, n: Note) -> Result<(), String> {
    let (app, l) = (app.clone(), lang(app));
    let buttons = buttons(&n, l);
    #[cfg(windows)]
    {
        let id = app.config().identifier.clone();
        toast::show(&id, &n.clone(), &buttons, move |what| answer(&app, &n, what))
    }
    #[cfg(target_os = "macos")]
    {
        use mac_notification_sys::{MainButton, Notification, NotificationResponse};
        let _ = mac_notification_sys::set_application(&app.config().identifier);
        // A Mac shows one button of ours and "Ignore". With a code, the button opens a little menu.
        std::thread::spawn(move || {
            let own: Vec<&str> = buttons.iter().filter(|b| b.0 != "ignore").map(|b| b.1.as_str()).collect();
            let mut m = Notification::new();
            m.title(&n.title).subtitle(&n.text).message(&n.more).close_button(text::N_IGNORE.get(l)).wait_for_click(true);
            match own[..] {
                [] => {}
                [one] => _ = m.main_button(MainButton::SingleAction(one)),
                _ => _ = m.main_button(MainButton::DropdownActions(text::N_OPTIONS.get(l), &own)),
            }
            match m.send() {
                Ok(NotificationResponse::Click) => answer(&app, &n, "open"),
                Ok(NotificationResponse::ActionButton(t)) => answer(&app, &n, buttons.iter().find(|b| b.1 == t).map_or("", |b| b.0)),
                _ => {}
            }
        });
        Ok(())
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    {
        std::thread::spawn(move || {
            // The text comes from a stranger, and many Linux desktops read it as HTML.
            let text = [n.text.as_str(), n.more.as_str()].into_iter().filter(|t| !t.is_empty()).collect::<Vec<_>>().join("\n").replace('&', "&amp;").replace('<', "&lt;");
            let mut m = notify_rust::Notification::new();
            m.appname("Foldwing").icon("foldwing").summary(&n.title).body(&text).action("default", "Foldwing");
            for (what, label) in &buttons {
                m.action(what, label);
            }
            if let Ok(h) = m.show() {
                h.wait_for_action(|a| answer(&app, &n, if a == "default" { "open" } else { a }));
            }
        });
        Ok(())
    }
}
fn home(app: &AppHandle) -> Result<PathBuf, Box<dyn std::error::Error>> {
    #[cfg(debug_assertions)]
    if let Some(h) = std::env::var_os("FOLDWING_HOME") {
        return Ok(h.into());
    }
    Ok(app.path().app_data_dir()?)
}
fn tray(app: &AppHandle, l: text::Lang) -> tauri::Result<()> {
    let menu = Menu::with_items(app, &[&MenuItem::with_id(app, "show", text::SHOW.get(l), true, None::<&str>)?, &MenuItem::with_id(app, "quit", text::QUIT.get(l), true, None::<&str>)?])?;
    TrayIconBuilder::with_id("main")
        .icon(tauri::include_image!("icons/32x32.png"))
        .tooltip("Foldwing")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, e| match e.id().as_ref() {
            "show" => show(app),
            "quit" => update::leave(app),
            _ => {}
        })
        .on_tray_icon_event(|t, e| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = e {
                show(t.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}
fn link_in(args: &[String]) -> Option<&String> {
    args.iter().skip(1).find(|a| a.to_lowercase().starts_with("mailto:"))
}
fn main() {
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| {
            show(app);
            if let Some(l) = link_in(&args) {
                write_to(app, l);
            }
        }))
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        // The window shows Foldwing and nothing else, whatever an email tries.
        .plugin(tauri::plugin::Builder::<tauri::Wry>::new("stay").on_navigation(|_, u| u.scheme() == "tauri" || u.host_str() == Some("tauri.localhost") || cfg!(debug_assertions) && u.host_str() == Some("localhost")).build())
        .manage(update::Found::default())
        .manage(Waiting(Mutex::new(Some(vec![]))))
        .invoke_handler(tauri::generate_handler![ask, language, ready, try_notification, dress, open_link, open_file, save_file, pick_files, update::look_for_update, update::fetch_update, update::install_update])
        .register_asynchronous_uri_scheme_protocol("letter", |ctx, req, answer| {
            let core = ctx.app_handle().state::<Core>().inner().clone();
            let path = req.uri().path().to_string();
            tauri::async_runtime::spawn(async move {
                let (code, kind, data) = match core.picture(&path).await {
                    Ok((kind, data)) => (200, kind, data),
                    Err(_) => (404, "text/plain".into(), vec![]),
                };
                let r = tauri::http::Response::builder().status(code).header("Content-Type", kind).header("X-Content-Type-Options", "nosniff").header("Cache-Control", "private, max-age=3600").body(data);
                if let Ok(r) = r {
                    answer.respond(r);
                }
            });
        })
        .setup(|app| {
            let h = app.handle().clone();
            if let Some(d) = opened(&h) {
                let _ = std::fs::remove_dir_all(d);
            }
            let (on, open) = (h.clone(), h.clone());
            let heard = move |e: Event| {
                if let Event::Notify(n) = &e {
                    let _ = tell(&on, n.clone());
                }
                let _ = on.emit("engine", e);
            };
            let locale = sys_locale::get_locale().unwrap_or_default();
            // The engine's workers need the runtime of the app around them.
            let runtime = tauri::async_runtime::handle();
            let _inside = runtime.inner().enter();
            let core = Engine::start(&home(&h)?, Arc::new(vault::System), locale.clone(), h.package_info().version.to_string(), heard, move |u| _ = browse(&open, &u))?;
            let l = text::Lang::choose(&core.db().settings().lang, &locale);
            app.manage(core);
            #[cfg(windows)]
            if let Err(e) = toast::introduce(&h.config().identifier, &home(&h)?) {
                eprintln!("notifications: {e}");
            }
            // Some Linux desktops have no place for it.
            let _ = tray(&h, l);
            if let Some(l) = link_in(&std::env::args().collect::<Vec<_>>()) {
                write_to(&h, l);
            }
            if !update::quiet(&h) {
                show(&h);
            }
            Ok(())
        })
        .on_window_event(|w, e| match e {
            WindowEvent::CloseRequested { api, .. } => {
                let stay = w.state::<Core>().db().settings().stay;
                if stay {
                    api.prevent_close();
                    let _ = w.hide();
                } else {
                    update::leave(w.app_handle());
                }
            }
            WindowEvent::DragDrop(DragDropEvent::Drop { paths, .. }) => {
                let files = uploads(paths);
                if !files.is_empty() {
                    let _ = w.emit("dropped", files);
                }
            }
            _ => {}
        })
        .build(tauri::generate_context!())
        .expect("the window could not be opened");
    app.run(|_app, _e| {
        #[cfg(target_os = "macos")]
        match _e {
            tauri::RunEvent::Reopen { .. } => show(_app),
            tauri::RunEvent::Opened { urls } => urls.iter().for_each(|u| { show(_app); write_to(_app, u.as_str()) }),
            _ => {}
        }
    });
}

#[test]
fn mail_links() {
    let d = mailto("mailto:a@x.test,b%40x.test?subject=Hi%20there&cc=c@x.test&body=1%20%3C%202%0Ab&attach=/etc/passwd").unwrap();
    assert_eq!(d.to.iter().map(|p| p.email.as_str()).collect::<Vec<_>>(), ["a@x.test", "b@x.test"]);
    assert_eq!((d.subject.as_str(), d.cc.len(), d.html.as_str(), d.files.len()), ("Hi there", 1, "1 &lt; 2<br>b", 0));
    assert!(mailto("https://x.test").is_none());
}
#[test]
fn file_names() {
    assert_eq!(bare("../../etc/passwd"), "_.._etc_passwd");
    assert_eq!(bare("invoice\u{202e}fdp.exe"), "invoice_fdp.exe");
    assert_eq!(std::path::Path::new(&bare("تقرير.pdf")).extension().unwrap(), "pdf");
}
