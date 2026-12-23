//! Xtractor: turns a Region of the screen into text, on the user's own machine.
//! Words in capitals are terms from GLOSSARY.md.

mod capture;
mod clipboard;
mod destination;
pub mod extraction;
mod glass;
mod hotkey;
mod indicator;
mod language;
mod permission;
mod region;
mod settings;
mod setup;
mod temp;
mod tray;
mod update;
mod window;

use tauri::{AppHandle, Manager, RunEvent};

pub fn run() {
    tauri::Builder::default()
        // Opening Xtractor again shows Settings: the way in when the Tray icon is hidden.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_settings(app)
        }))
        .plugin(tauri_plugin_log::Builder::new().level(log::LevelFilter::Info).build())
        .plugin(tauri_nspanel::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .plugin(tauri_plugin_dialog::init())
        .plugin(hotkey::plugin())
        .invoke_handler(tauri::generate_handler![
            settings::get_settings,
            settings::set_destination,
            settings::choose_reader_app,
            settings::reset_reader_app,
            settings::choose_text_folder,
            settings::reset_text_folder,
            settings::show_text_folder,
            settings::set_start_at_login,
            settings::set_check_updates,
            hotkey::set_hotkey,
            hotkey::record_hotkey,
            glass::has_glass,
            indicator::indicator_shaped,
            setup::setup_state,
            setup::request_screen_recording,
            setup::reopen,
            setup::open_settings,
            setup::finish_setup,
        ])
        .setup(|app| {
            // No Dock icon: Xtractor lives in the Tray.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            let app = app.handle();
            app.manage(settings::Store::load(app));
            region::sweep();
            tray::create(app)?;
            indicator::create(app)?;
            hotkey::register(app);
            settings::refresh_start_at_login(app);
            log::info!(
                "Xtractor {} started; Screen Recording granted: {}",
                env!("CARGO_PKG_VERSION"),
                permission::granted()
            );
            // The engine's first run is slow, so it happens now rather than in the first Capture
            // (ADR 0003).
            std::thread::spawn(extraction::warm_up);
            update::start(app);
            if !app.state::<settings::Store>().get().set_up {
                setup::open(app)?;
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("could not start Xtractor")
        .run(|app, event| match event {
            // Closing Settings or Setup must not quit: only Quit (which sets `code`) ends Xtractor.
            RunEvent::ExitRequested { api, code: None, .. } => api.prevent_exit(),
            #[cfg(target_os = "macos")]
            RunEvent::Reopen { .. } => show_settings(app),
            _ => {}
        });
}

fn show_settings(app: &AppHandle) {
    if let Err(err) = settings::open(app) {
        log::error!("could not open Settings: {err}");
    }
}
