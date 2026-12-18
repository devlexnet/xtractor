//! A Capture: from the Hotkey to the Extracted Text reaching its Destination.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use tauri::{AppHandle, Manager};

use crate::extraction::{self, Extraction};
use crate::indicator::Ended;
use crate::settings::Store;
use crate::{destination, indicator, permission, region, setup, tray};

/// One Capture at a time: the Hotkey does nothing while this is set.
static RUNNING: AtomicBool = AtomicBool::new(false);

pub fn start(app: &AppHandle) {
    let pressed = Instant::now();
    if RUNNING.swap(true, Ordering::SeqCst) {
        // Logged so that "the Hotkey did nothing" can be told from "the Hotkey never arrived".
        log::info!("Capture: not started, one is already running");
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        run(&app, pressed);
        RUNNING.store(false, Ordering::SeqCst);
    });
}

fn run(app: &AppHandle, pressed: Instant) {
    if !permission::granted() {
        log::warn!("Capture: Screen Recording is not granted; opening Setup");
        if let Err(err) = setup::open(app) {
            log::error!("could not open Setup: {err}");
        }
        return;
    }
    // By the time the Region is marked the engine is awake (ADR 0003).
    std::thread::spawn(extraction::wake);
    let marked = match region::mark() {
        Ok(Some(marked)) => marked,
        Ok(None) => {
            log::info!("Capture: cancelled");
            return;
        }
        Err(err) => {
            log::error!("Capture: could not mark a Region: {err}");
            return;
        }
    };
    indicator::working(app);
    tray::working(app, true);
    let to_crosshair = marked.requested.duration_since(pressed).as_millis();
    // The Extracted Text itself is never logged, only its size.
    let extracted = extraction::extract(&marked.screenshot);
    let reading = marked.released.elapsed().as_millis();
    let (ended, text) = match extracted {
        Ok(Extraction::Text(text)) => {
            let delivered = destination::deliver(&text, &app.state::<Store>().get());
            log::info!(
                "Capture: {delivered:?}; Hotkey to crosshair asked for {to_crosshair} ms; release to read {reading} ms, to delivered {} ms; {} lines, {} characters, Screenshot {} kB",
                marked.released.elapsed().as_millis(),
                text.lines().count(),
                text.chars().count(),
                marked.screenshot.len() / 1000
            );
            (Ended::from(delivered), Some(text))
        }
        Ok(Extraction::NoText) => {
            log::info!("Capture: No Text after {} ms", marked.released.elapsed().as_millis());
            (Ended::NoText, None)
        }
        Err(err) => {
            log::error!("Capture: Extraction Failure: {err}");
            (Ended::Failed, None)
        }
    };
    tray::working(app, false);
    indicator::ended(app, ended, text.as_deref());
    setup::captured(app, ended, text.as_deref());
}
