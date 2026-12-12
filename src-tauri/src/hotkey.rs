//! The global Hotkey that starts a Capture.

use std::str::FromStr;
use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{plugin::TauriPlugin, AppHandle, Manager, Wry};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use crate::settings::Store;
use crate::{capture, tray};

/// ⌃⌥W: under the left hand, and free of Zpeak's and Rectangle's ⌃⌥ letters (SPEC: Behaviour).
pub const DEFAULT: &str = "control+alt+KeyW";

/// The Hotkey could not be registered, so the Tray icon warns and Settings asks for another.
static TAKEN: AtomicBool = AtomicBool::new(false);

pub fn plugin() -> TauriPlugin<Wry> {
    tauri_plugin_global_shortcut::Builder::new()
        .with_handler(|app, _shortcut, event| {
            if event.state() == ShortcutState::Pressed {
                capture::start(app);
            }
        })
        .build()
}

pub fn taken() -> bool {
    TAKEN.load(Ordering::Relaxed)
}

/// Registers the user's Hotkey at launch.
pub fn register(app: &AppHandle) {
    let accelerator = app.state::<Store>().get().hotkey;
    let bound = Shortcut::from_str(&accelerator)
        .map_err(|err| err.to_string())
        .and_then(|shortcut| bind(app, shortcut));
    if let Err(err) = bound {
        log::error!("could not register Hotkey {accelerator}: {err}");
    }
    tray::sync(app);
}

fn bind(app: &AppHandle, shortcut: Shortcut) -> Result<(), String> {
    let bound = app.global_shortcut().register(shortcut).map_err(|err| err.to_string());
    TAKEN.store(bound.is_err(), Ordering::Relaxed);
    if bound.is_ok() {
        log::info!("Hotkey registered: {}", shortcut.into_string());
    }
    bound
}

/// Lets go of the Hotkey while Settings or Setup records a new one, so pressing the current keys
/// is heard by the recorder and does not start a Capture; takes it back when recording stops.
#[tauri::command]
pub fn record_hotkey(app: AppHandle, on: bool) {
    let Ok(current) = Shortcut::from_str(&app.state::<Store>().get().hotkey) else {
        return;
    };
    if on {
        let _ = app.global_shortcut().unregister(current);
    } else if !app.global_shortcut().is_registered(current) {
        let _ = bind(&app, current);
        tray::sync(&app);
    }
}

/// Rebinds the Hotkey. Returns a warning, but keeps the binding, when macOS or another app holds
/// the keys.
#[tauri::command]
pub fn set_hotkey(app: AppHandle, accelerator: String) -> Result<Option<String>, String> {
    let new = Shortcut::from_str(&accelerator).map_err(|err| format!("Not a valid Hotkey: {err}"))?;
    if new.mods.is_empty() {
        return Err("A Hotkey needs at least one modifier key, such as ⌃ or ⌥.".into());
    }
    let store = app.state::<Store>();
    if let Ok(old) = Shortcut::from_str(&store.get().hotkey) {
        let _ = app.global_shortcut().unregister(old);
    }
    store.update(|settings| settings.hotkey = new.into_string());
    let warning = bind(&app, new).err().map(|err| {
        log::error!("could not register Hotkey {}: {err}", new.into_string());
        "macOS or another app already uses these keys, so this Hotkey may not fire.".to_string()
    });
    tray::sync(&app);
    Ok(warning)
}

/// "control+alt+KeyW" as the keys look on a Mac: "⌃⌥W".
pub fn pretty(accelerator: &str) -> String {
    let mut parts: Vec<&str> = accelerator.split('+').collect();
    let key = parts.pop().unwrap_or_default();
    let held = |names: &[&str]| parts.iter().any(|part| names.contains(&part.to_lowercase().as_str()));
    let mut keys = String::new();
    for (names, symbol) in [
        (&["control", "ctrl"][..], '⌃'),
        (&["alt", "option"][..], '⌥'),
        (&["shift"][..], '⇧'),
        (&["super", "cmd", "command", "meta"][..], '⌘'),
    ] {
        if held(names) {
            keys.push(symbol);
        }
    }
    let key = ["Key", "Digit", "Arrow"]
        .iter()
        .find_map(|prefix| key.strip_prefix(prefix))
        .unwrap_or(key);
    keys + key
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_the_keys_as_on_a_mac() {
        assert_eq!(pretty(DEFAULT), "⌃⌥W");
        assert_eq!(pretty("shift+super+Digit4"), "⇧⌘4");
        assert_eq!(pretty("alt+control+F5"), "⌃⌥F5");
    }

    #[test]
    fn the_default_is_a_hotkey_the_system_accepts() {
        let shortcut = Shortcut::from_str(DEFAULT).unwrap();
        assert!(!shortcut.mods.is_empty());
        assert_eq!(shortcut.into_string(), DEFAULT);
    }
}
