//! New versions from GitHub Releases.
//!
//! No signing key exists for Foldwing, because a key would have to be kept somewhere.
//! Instead, a download must come from this project's own releases over HTTPS, and must
//! have the SHA-256 that GitHub itself worked out when the file was uploaded.
use foldwing_shared::{Event, Release};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, State};

const LATEST: &str = "https://api.github.com/repos/iN4sser/Foldwing/releases/latest";
const FILES: &str = "https://github.com/iN4sser/Foldwing/releases/download/";

#[derive(Deserialize)]
struct Latest {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    assets: Vec<Asset>,
}
#[derive(Deserialize, Clone)]
pub struct Asset {
    name: String,
    browser_download_url: String,
    digest: Option<String>,
}
#[derive(Default)]
pub struct Found {
    asset: Mutex<Option<Asset>>,
    /// The version that is ready, and on Windows its installer.
    ready: Mutex<Option<(String, Vec<u8>)>>,
}

/// How this copy can replace itself: the ending of the right file, and what gets replaced.
fn way() -> Option<(&'static str, PathBuf)> {
    if cfg!(windows) {
        return Some(("-setup.exe", std::env::temp_dir()));
    }
    if cfg!(target_os = "macos") {
        let app = std::env::current_exe().ok()?.ancestors().find(|p| p.extension().is_some_and(|e| e == "app"))?.to_path_buf();
        // Opened straight from the download, macOS runs a copy that can't be replaced.
        return (!app.to_string_lossy().contains("/AppTranslocation/") && !app.starts_with("/Volumes")).then_some((".app.tar.gz", app));
    }
    // A .deb belongs to the package manager.
    std::env::var_os("APPIMAGE").map(|p| (".AppImage", p.into()))
}
fn newer(tag: &str, own: &str) -> bool {
    let read = |v: &str| v.trim_start_matches('v').split('.').map(|n| n.parse::<u32>().ok()).collect::<Option<Vec<_>>>();
    matches!((read(tag), read(own)), (Some(a), Some(b)) if a > b)
}
/// Debug builds can use a local server to rehearse an update.
fn source() -> (String, String) {
    #[cfg(debug_assertions)]
    if let Ok(u) = std::env::var("FOLDWING_UPDATE_URL") {
        return (format!("{u}/latest"), u);
    }
    (LATEST.into(), FILES.into())
}
fn client() -> Result<reqwest::Client, String> {
    let b = reqwest::Client::builder().user_agent("Foldwing").connect_timeout(std::time::Duration::from_secs(20));
    b.build().map_err(|_| "no-update".into())
}

#[tauri::command]
pub async fn look_for_update(app: AppHandle, found: State<'_, Found>) -> Result<Option<Release>, String> {
    let (latest, files) = source();
    let r = client()?.get(latest).header("Accept", "application/vnd.github+json").send().await.map_err(|_| "offline")?;
    // Nothing is published yet.
    if r.status() == 404 {
        return Ok(None);
    }
    let l: Latest = r.error_for_status().map_err(|_| "offline")?.json().await.map_err(|_| "no-update")?;
    if !newer(&l.tag_name, &app.package_info().version.to_string()) {
        return Ok(None);
    }
    let asset = way().and_then(|(end, _)| l.assets.into_iter().find(|a| a.name.ends_with(end) && a.digest.is_some() && a.browser_download_url.starts_with(&files)));
    let automatic = asset.is_some();
    *found.asset.lock().unwrap() = asset;
    Ok(Some(Release { version: l.tag_name.trim_start_matches('v').into(), notes: l.body.unwrap_or_default(), automatic }))
}

/// Downloads the new version, checks it and puts it in place. It starts to work with the next start.
#[tauri::command]
pub async fn fetch_update(app: AppHandle, found: State<'_, Found>) -> Result<(), String> {
    let asset = found.asset.lock().unwrap().clone().ok_or("no-update")?;
    if found.ready.lock().unwrap().as_ref().is_some_and(|r| r.0 == asset.name) {
        return Ok(());
    }
    let mut r = client()?.get(&asset.browser_download_url).send().await.and_then(|r| r.error_for_status()).map_err(|_| "offline")?;
    let total = r.content_length().unwrap_or(0).max(1) as f32;
    let (mut data, mut told) = (vec![], 0.);
    while let Some(c) = r.chunk().await.map_err(|_| "offline")? {
        data.extend_from_slice(&c);
        let p = (data.len() as f32 / total).min(0.99);
        if p - told > 0.01 {
            told = p;
            let _ = app.emit("engine", Event::Progress(p));
        }
    }
    let sum: String = Sha256::digest(&data).iter().map(|b| format!("{b:02x}")).collect();
    if asset.digest.as_deref() != Some(&format!("sha256:{sum}")) {
        return Err("no-update".into());
    }
    if !cfg!(windows) {
        let (_, place) = way().ok_or("no-update")?;
        put(&data, &place).map_err(|_| "no-write")?;
        data.clear();
    }
    *found.ready.lock().unwrap() = Some((asset.name, data));
    Ok(())
}
/// Starts the new version. A quiet update only happens while the window is closed, and keeps it closed.
#[tauri::command]
pub async fn install_update(app: AppHandle, found: State<'_, Found>, quiet: bool) -> Result<(), String> {
    if quiet && app.get_webview_window("main").is_none_or(|w| w.is_visible().unwrap_or(true)) {
        return Ok(());
    }
    fetch_update(app.clone(), found.clone()).await?;
    if quiet && let Ok(d) = app.path().app_cache_dir() {
        let _ = std::fs::create_dir_all(&d).and_then(|_| std::fs::write(d.join(QUIET), ""));
    }
    if cfg!(windows) {
        // The installer starts the new version when it is done.
        run(&app, &["/P", "/R", "/UPDATE"]).map_err(|_| "no-write")?;
        app.exit(0);
        return Ok(());
    }
    app.restart()
}
const QUIET: &str = "quiet";
/// Whether this start follows a quiet update, so the window stays closed.
pub fn quiet(app: &AppHandle) -> bool {
    let Ok(f) = app.path().app_cache_dir().map(|d| d.join(QUIET)) else { return false };
    let fresh = std::fs::metadata(&f).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() < 300));
    let _ = std::fs::remove_file(f);
    fresh
}
/// Ends the app. On Windows a waiting update is installed now, without a window.
pub fn leave(app: &AppHandle) {
    if cfg!(windows) {
        let _ = run(app, &["/S", "/UPDATE"]);
    }
    app.exit(0);
}
fn run(app: &AppHandle, args: &[&str]) -> std::io::Result<()> {
    let Some((name, data)) = app.state::<Found>().ready.lock().unwrap().take() else { return Ok(()) };
    let file = std::env::temp_dir().join(format!("{}-{name}", std::process::id()));
    std::fs::write(&file, data)?;
    std::process::Command::new(file).args(args).spawn().map(|_| ())
}
fn put(data: &[u8], place: &Path) -> std::io::Result<()> {
    let id = std::process::id();
    let parent = place.parent().ok_or(std::io::ErrorKind::NotFound)?;
    if cfg!(target_os = "macos") {
        // Beside the old one, so that the last step is only a change of names.
        let room = parent.join(format!(".foldwing-{id}"));
        let done = (|| {
            std::fs::create_dir(&room)?;
            let pack = room.join("new.tar.gz");
            std::fs::write(&pack, data)?;
            let ok = std::process::Command::new("/usr/bin/tar").arg("-xzf").arg(&pack).arg("-C").arg(&room).status()?.success();
            let fresh = std::fs::read_dir(&room)?.flatten().map(|e| e.path()).find(|p| p.extension().is_some_and(|e| e == "app"));
            let (true, Some(fresh)) = (ok, fresh) else { return Err(std::io::ErrorKind::InvalidData.into()) };
            let old = room.join("old");
            std::fs::rename(place, &old)?;
            std::fs::rename(&fresh, place).inspect_err(|_| _ = std::fs::rename(&old, place))
        })();
        let _ = std::fs::remove_dir_all(&room);
        return done;
    }
    let fresh = parent.join(format!(".foldwing-{id}"));
    let done = std::fs::write(&fresh, data).and_then(|_| std::fs::set_permissions(&fresh, std::fs::metadata(place)?.permissions())).and_then(|_| std::fs::rename(&fresh, place));
    if done.is_err() {
        let _ = std::fs::remove_file(&fresh);
    }
    done
}

#[test]
fn versions() {
    assert!(newer("v0.10.0", "0.9.9"));
    assert!(!newer("v0.1.0", "0.1.0"));
    assert!(!newer("trial", "0.1.0"));
    assert!(!newer("v0.0.9", "0.1.0"));
}
