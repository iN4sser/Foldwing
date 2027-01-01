//! Notifications on Windows.
use foldwing_shared::Note;
use std::path::Path;
use tauri_winrt_notification::Toast;
use windows::{UI::Notifications::{NotificationSetting, ToastNotificationManager}, core::HSTRING};

/// Windows drops the notifications of a program it does not know, without a word. The installer's
/// shortcut makes Foldwing known, but a person can delete or move that, so Foldwing says it too.
pub fn introduce(id: &str, home: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let icon = home.join("icon.png");
    std::fs::write(&icon, include_bytes!("../icons/128x128.png"))?;
    let key = windows_registry::CURRENT_USER.create(format!("Software\\Classes\\AppUserModelId\\{id}"))?;
    key.set_string("DisplayName", "Foldwing")?;
    key.set_string("IconUri", icon.to_string_lossy().as_ref())?;
    Ok(())
}
pub fn show(id: &str, n: &Note, buttons: &[(&str, String)], click: impl Fn(&str) + Send + 'static) -> Result<(), String> {
    let off = || "no-notify".to_string();
    let toast = Toast::new(id).title(&n.title).text1(&n.text).text2(&n.more).on_activated(move |what| { click(what.as_deref().unwrap_or("open")); Ok(()) });
    buttons.iter().fold(toast, |t, (what, label)| t.add_button(label, what)).show().map_err(|_| off())?;
    let setting = ToastNotificationManager::CreateToastNotifierWithId(&HSTRING::from(id)).and_then(|n| n.Setting());
    // Windows may not know the setting before the first notification is through. That is no "off".
    if setting.is_ok_and(|s| s != NotificationSetting::Enabled) { Err(off()) } else { Ok(()) }
}
#[test]
#[ignore = "needs a Windows desktop"]
fn windows_keeps_it() {
    let (id, home) = ("io.github.in4sser.foldwing.test", tempfile::tempdir().unwrap());
    introduce(id, home.path()).unwrap();
    let n = Note { title: "Omar".into(), text: "Coffee <b>&".into(), more: "It's \"now\"".into(), ..Default::default() };
    show(id, &n, &[("read", "Mark as read".into())], |_| ()).unwrap();
    std::thread::sleep(std::time::Duration::from_secs(3));
    let n = ToastNotificationManager::History().unwrap().GetHistoryWithId(&HSTRING::from(id)).unwrap().Size().unwrap();
    windows_registry::CURRENT_USER.remove_tree(format!("Software\\Classes\\AppUserModelId\\{id}")).unwrap();
    assert_eq!(n, 1);
}
