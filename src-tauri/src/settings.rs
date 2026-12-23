//! The user's settings, stored as JSON in the app's config folder, and the Settings window.

use std::path::{Path, PathBuf};
use std::sync::RwLock;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;

use crate::{destination, hotkey, language, update, window};

const LABEL: &str = "settings";

/// Where Extracted Text goes when a Capture finishes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Destination {
    #[default]
    Copy,
    Open,
    Both,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub hotkey: String,
    pub destination: Destination,
    /// The Reader App the user picked, as the path of its bundle. None: the system's default app
    /// for plain text.
    pub reader_app: Option<String>,
    /// The folder Open writes its files into. None: the system's temporary folder, which macOS
    /// clears by itself.
    pub text_folder: Option<String>,
    /// Ask GitHub once a day whether there is a newer version. Off until the user turns it on.
    pub check_updates: bool,
    /// Setup was finished once; until then it opens at launch.
    pub set_up: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            hotkey: hotkey::DEFAULT.into(),
            destination: Destination::Copy,
            reader_app: None,
            text_folder: None,
            check_updates: false,
            set_up: false,
        }
    }
}

pub struct Store {
    path: Option<PathBuf>,
    settings: RwLock<Settings>,
}

impl Store {
    pub fn load(app: &AppHandle) -> Self {
        let path = app.path().app_config_dir().ok().map(|dir| dir.join("settings.json"));
        let settings = path.as_deref().map(read).unwrap_or_default();
        Self {
            path,
            settings: RwLock::new(settings),
        }
    }

    pub fn get(&self) -> Settings {
        self.settings.read().unwrap().clone()
    }

    pub fn update(&self, change: impl FnOnce(&mut Settings)) {
        let mut settings = self.settings.write().unwrap();
        change(&mut settings);
        let Some(path) = &self.path else { return };
        if let Err(err) = write(path, &settings) {
            log::error!("could not save settings: {err}");
        }
    }
}

/// The settings in `path`; the defaults when it is missing or unreadable.
fn read(path: &Path) -> Settings {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}

fn write(path: &Path, settings: &Settings) -> std::io::Result<()> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    std::fs::write(path, serde_json::to_string_pretty(settings)?)
}

/// What the Settings window shows.
#[derive(Serialize)]
pub struct View {
    hotkey: String,
    /// Another app holds the Hotkey, so it may not fire.
    hotkey_taken: bool,
    destination: Destination,
    reader_name: String,
    reader_is_default: bool,
    /// The app macOS opens text files with, offered as the default.
    default_reader_name: String,
    /// The folder Open writes into, as the user would write it.
    text_folder: String,
    text_folder_is_temporary: bool,
    start_at_login: bool,
    check_updates: bool,
    /// The user's languages that this Mac does not read.
    unread: language::Unread,
}

fn view(app: &AppHandle) -> View {
    let settings = app.state::<Store>().get();
    View {
        hotkey: settings.hotkey,
        hotkey_taken: hotkey::taken(),
        destination: settings.destination,
        reader_name: destination::reader_name(settings.reader_app.as_deref()),
        reader_is_default: settings.reader_app.is_none(),
        default_reader_name: destination::reader_name(None),
        text_folder: settings
            .text_folder
            .as_deref()
            .map_or_else(|| "A temporary folder".into(), tilde),
        text_folder_is_temporary: settings.text_folder.is_none(),
        start_at_login: app.autolaunch().is_enabled().unwrap_or(false),
        check_updates: settings.check_updates,
        unread: language::unread(),
    }
}

pub fn open(app: &AppHandle) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(LABEL) {
        window.show()?;
        return window.set_focus();
    }
    let height = 500.0 + language::unread().room();
    let window = window::open(app, LABEL, "settings.html", "Xtractor Settings", 540.0, height)?;
    // An app without a Dock icon is not brought forward by showing a window.
    #[cfg(target_os = "macos")]
    app.show()?;
    window.set_focus()
}

#[tauri::command]
pub fn get_settings(app: AppHandle) -> View {
    view(&app)
}

#[tauri::command]
pub fn set_destination(app: AppHandle, destination: Destination) -> View {
    app.state::<Store>()
        .update(|settings| settings.destination = destination);
    view(&app)
}

/// Lets the user pick the Reader App from their applications. Unchanged when they cancel.
#[tauri::command]
pub async fn choose_reader_app(app: AppHandle) -> View {
    let picked = app
        .dialog()
        .file()
        .set_directory("/Applications")
        .add_filter("Applications", &["app"])
        .blocking_pick_file();
    if let Some(path) = picked.and_then(|file| file.into_path().ok()) {
        let path = path.to_string_lossy().into_owned();
        app.state::<Store>().update(|settings| settings.reader_app = Some(path));
    }
    view(&app)
}

/// Lets the user pick the folder Open writes its files into, where they are then kept.
#[tauri::command]
pub async fn choose_text_folder(app: AppHandle) -> View {
    if let Some(path) = app
        .dialog()
        .file()
        .blocking_pick_folder()
        .and_then(|folder| folder.into_path().ok())
    {
        let path = path.to_string_lossy().into_owned();
        app.state::<Store>()
            .update(|settings| settings.text_folder = Some(path));
    }
    view(&app)
}

/// Goes back to the temporary folder.
#[tauri::command]
pub fn reset_text_folder(app: AppHandle) -> View {
    app.state::<Store>().update(|settings| settings.text_folder = None);
    view(&app)
}

/// Shows the folder Open writes into in Finder.
#[tauri::command]
pub fn show_text_folder(app: AppHandle) -> Result<(), String> {
    let folder = destination::text_folder(&app.state::<Store>().get()).map_err(|err| err.to_string())?;
    let status = std::process::Command::new("/usr/bin/open")
        .arg(&folder)
        .status()
        .map_err(|err| err.to_string())?;
    if status.success() {
        Ok(())
    } else {
        Err("Finder could not open the folder.".into())
    }
}

/// A path with the user's home folder written as "~".
fn tilde(path: &str) -> String {
    match std::env::var("HOME") {
        Ok(home) if path == home => "~".into(),
        Ok(home) => path
            .strip_prefix(&format!("{home}/"))
            .map_or_else(|| path.into(), |rest| format!("~/{rest}")),
        Err(_) => path.into(),
    }
}

/// Goes back to the system's default app for plain text.
#[tauri::command]
pub fn reset_reader_app(app: AppHandle) -> View {
    app.state::<Store>().update(|settings| settings.reader_app = None);
    view(&app)
}

#[tauri::command]
pub fn set_start_at_login(app: AppHandle, on: bool) -> Result<View, String> {
    start_at_login(&app, on)?;
    Ok(view(&app))
}

#[tauri::command]
pub fn set_check_updates(app: AppHandle, on: bool) -> View {
    app.state::<Store>().update(|settings| settings.check_updates = on);
    if on {
        update::check_now(&app);
    }
    view(&app)
}

/// The login item names Xtractor by where it was when start at login was turned on. An installed
/// copy points it at itself at every launch, so it stays right after the app is moved into
/// Applications or replaced there. A build run from anywhere else leaves it alone.
pub fn refresh_start_at_login(app: &AppHandle) {
    let installed =
        std::env::current_exe().is_ok_and(|here| here.components().any(|part| part.as_os_str() == "Applications"));
    let launcher = app.autolaunch();
    if installed && launcher.is_enabled().unwrap_or(false) {
        if let Err(err) = launcher.enable() {
            log::warn!("could not point start at login at this copy of Xtractor: {err}");
        }
    }
}

pub fn start_at_login(app: &AppHandle, on: bool) -> Result<(), String> {
    let launcher = app.autolaunch();
    let changed = if on { launcher.enable() } else { launcher.disable() };
    changed.map_err(|err| format!("Could not change start at login: {err}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_missing_file_gives_the_defaults() {
        let settings = read(Path::new("/nonexistent/settings.json"));
        assert_eq!(settings, Settings::default());
        assert_eq!(settings.destination, Destination::Copy);
        assert!(!settings.set_up);
    }

    #[test]
    fn settings_survive_a_save() {
        let path = std::env::temp_dir().join(format!("xtractor-settings-test-{}.json", std::process::id()));
        let saved = Settings {
            hotkey: "control+alt+KeyQ".into(),
            destination: Destination::Both,
            reader_app: Some("/Applications/Notes.app".into()),
            text_folder: Some("/Users/someone/Documents/Xtractor".into()),
            check_updates: true,
            set_up: true,
        };
        write(&path, &saved).unwrap();
        assert_eq!(read(&path), saved);
        std::fs::remove_file(&path).unwrap();
    }

    #[test]
    fn a_file_from_an_older_version_keeps_what_it_has() {
        let settings: Settings = serde_json::from_str(r#"{"destination":"open","gone":1}"#).unwrap();
        assert_eq!(settings.destination, Destination::Open);
        assert_eq!(settings.hotkey, hotkey::DEFAULT);
        assert!(
            !settings.check_updates,
            "nobody is signed up for checks they did not ask for"
        );
    }
}
