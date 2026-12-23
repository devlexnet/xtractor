//! Setup: the guided steps on first launch (SPEC: Setup).

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_autostart::ManagerExt;

use crate::indicator::Ended;
use crate::settings::{self, Store};
use crate::{language, permission, window};

const LABEL: &str = "setup";

pub fn open(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.show()?;
        return window.set_focus();
    }
    let window = window::open(
        app,
        LABEL,
        "setup.html",
        "Set up Xtractor",
        680.0,
        600.0 + language::unread().room(),
    )?;
    // An app without a Dock icon is not brought forward by showing a window.
    #[cfg(target_os = "macos")]
    app.show()?;
    window.set_focus()
}

/// What the Setup window shows.
#[derive(Serialize)]
pub struct State {
    /// Screen Recording is granted.
    permission: bool,
    hotkey: String,
    start_at_login: bool,
}

#[tauri::command]
pub fn setup_state(app: AppHandle) -> State {
    State {
        permission: permission::granted(),
        hotkey: app.state::<Store>().get().hotkey,
        start_at_login: app.autolaunch().is_enabled().unwrap_or(false),
    }
}

/// Asks macOS for Screen Recording. The first time macOS shows its own prompt; after that the
/// user turns Xtractor on in System Settings, which this opens.
#[tauri::command]
pub fn request_screen_recording() -> bool {
    if permission::request() {
        return true;
    }
    let pane = "x-apple.systempreferences:com.apple.preference.security?Privacy_ScreenCapture";
    if let Err(err) = std::process::Command::new("/usr/bin/open").arg(pane).status() {
        log::error!("could not open System Settings: {err}");
    }
    false
}

/// macOS only tells a running app about a new grant after it starts again.
#[tauri::command]
pub fn reopen(app: AppHandle) {
    log::info!("Setup: reopening Xtractor to pick up Screen Recording");
    app.restart();
}

#[tauri::command]
pub fn open_settings(app: AppHandle) -> Result<(), String> {
    settings::open(&app).map_err(|err| err.to_string())
}

#[tauri::command]
pub fn finish_setup(app: AppHandle, start_at_login: bool) -> Result<(), String> {
    settings::start_at_login(&app, start_at_login)?;
    app.state::<Store>().update(|settings| settings.set_up = true);
    log::info!("Setup finished; start at login: {start_at_login}");
    if let Some(window) = app.get_webview_window(LABEL) {
        window.close().map_err(|err| err.to_string())?;
    }
    Ok(())
}

#[derive(Clone, Serialize)]
struct Captured<'a> {
    how: Ended,
    text: Option<&'a str>,
}

/// Tells Setup's trial step how a Capture ended, when Setup is open.
pub fn captured(app: &AppHandle, how: Ended, text: Option<&str>) {
    if app.get_webview_window(LABEL).is_some() {
        let _ = app.emit_to(LABEL, "captured", Captured { how, text });
    }
}
