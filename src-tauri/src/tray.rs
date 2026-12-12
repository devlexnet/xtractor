//! The Tray icon and its menu (SPEC: Settings and Tray).

use std::sync::atomic::{AtomicBool, Ordering};

use tauri::{
    image::Image,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
    AppHandle, Manager, Wry,
};

use crate::settings::Store;
use crate::{capture, hotkey, settings};

const ID: &str = "xtractor";
const IDLE: &[u8] = include_bytes!("../icons/tray.png");
/// An Extraction is running.
const WORKING: &[u8] = include_bytes!("../icons/tray-working.png");
/// The Hotkey could not be registered.
const WARNING: &[u8] = include_bytes!("../icons/tray-warning.png");

static IS_WORKING: AtomicBool = AtomicBool::new(false);

/// The menu's Capture item, which names the Hotkey.
struct CaptureItem(MenuItem<Wry>);

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let capture = MenuItem::with_id(app, "capture", "Capture", true, None::<&str>)?;
    let settings = MenuItem::with_id(app, "settings", "Settings…", true, Some("Cmd+,"))?;
    let quit = MenuItem::with_id(app, "quit", "Quit Xtractor", true, Some("Cmd+Q"))?;
    let menu = Menu::with_items(app, &[&capture, &settings, &PredefinedMenuItem::separator(app)?, &quit])?;
    app.manage(CaptureItem(capture));

    TrayIconBuilder::with_id(ID)
        .icon_templated(Image::from_bytes(IDLE)?)
        .tooltip("Xtractor")
        .menu(&menu)
        .show_menu_on_left_click(true)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "capture" => capture::start(app),
            "settings" => {
                if let Err(err) = settings::open(app) {
                    log::error!("could not open Settings: {err}");
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}

/// Shows on the icon whether an Extraction is running.
pub fn working(app: &AppHandle, on: bool) {
    IS_WORKING.store(on, Ordering::Relaxed);
    sync(app);
}

/// Brings the icon, its tooltip and the Capture item in line with the Hotkey and what is running.
pub fn sync(app: &AppHandle) {
    let keys = hotkey::pretty(&app.state::<Store>().get().hotkey);
    let (icon, tooltip) = if IS_WORKING.load(Ordering::Relaxed) {
        (WORKING, "Xtractor is reading".to_string())
    } else if hotkey::taken() {
        (
            WARNING,
            format!("Another app uses {keys}. Choose a different Hotkey in Settings."),
        )
    } else {
        (IDLE, format!("Xtractor: press {keys} to capture text"))
    };
    if let Some(item) = app.try_state::<CaptureItem>() {
        let _ = item.0.set_text(format!("Capture   {keys}"));
    }
    let Some(tray) = app.tray_by_id(ID) else { return };
    // Templated, so macOS tints it for a light or dark menu bar.
    let shown = Image::from_bytes(icon).and_then(|icon| tray.set_icon_templated(Some(icon)));
    if let Err(err) = shown {
        log::error!("could not change the Tray icon: {err}");
    }
    let _ = tray.set_tooltip(Some(tooltip));
}
