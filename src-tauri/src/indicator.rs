//! The Indicator: a small card at the mouse cursor that shows an Extraction is running and then
//! how it ended.
//!
//! A non-activating panel created hidden at launch: showing it costs no window creation and never
//! takes focus from the app the user is in.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, LogicalPosition, LogicalSize, Manager, WebviewUrl};
use tauri_nspanel::{tauri_panel, CollectionBehavior, ManagerExt, PanelBuilder, PanelLevel, StyleMask};

use crate::destination::Delivered;
use crate::glass;

const LABEL: &str = "indicator";
// Room for the card and its corner marks; the rest of the panel is clear and lets clicks through.
const WIDTH: f64 = 400.0;
const HEIGHT: f64 = 96.0;
/// How far right of and below the cursor the panel starts.
const AWAY: f64 = 8.0;
/// "About a second" (SPEC: Behaviour).
const GLANCE: Duration = Duration::from_millis(1200);
/// Longer for an ending the user must read.
const READ: Duration = Duration::from_millis(2600);
/// How much of the Extracted Text the Indicator shows.
const PREVIEW: usize = 44;

tauri_panel! {
    panel!(IndicatorPanel {
        config: {
            can_become_key_window: false,
            can_become_main_window: false,
            is_floating_panel: true
        }
    })
}

/// Where the card for "Reading…" sits in the panel, so its glass is in place before it shows.
static WORKING: Mutex<Option<Shape>> = Mutex::new(None);

/// The card's place in the panel, measured by the page from its top left corner.
#[derive(Clone, Copy, Deserialize)]
pub struct Shape {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

/// Bumped on every show, so one ending's delayed hide never hides a newer Capture.
static GENERATION: AtomicU64 = AtomicU64::new(0);

/// How a Capture that got as far as Extraction ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Ended {
    Copied,
    Opened,
    CopiedAndOpened,
    CopiedInstead,
    NoText,
    Failed,
}

impl From<Delivered> for Ended {
    fn from(delivered: Delivered) -> Self {
        match delivered {
            Delivered::Copied => Ended::Copied,
            Delivered::Opened => Ended::Opened,
            Delivered::CopiedAndOpened => Ended::CopiedAndOpened,
            Delivered::CopiedInstead => Ended::CopiedInstead,
        }
    }
}

#[derive(Clone, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
enum Show {
    Working,
    Ended { how: Ended, preview: Option<String> },
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    PanelBuilder::<_, IndicatorPanel>::new(app, LABEL)
        .url(WebviewUrl::App("indicator.html".into()))
        .size(LogicalSize::new(WIDTH, HEIGHT).into())
        .level(PanelLevel::Status)
        .add_style_mask(StyleMask::empty().nonactivating_panel())
        // The web view must be transparent too, or it paints a white box round the card.
        .with_window(|window| {
            window
                .decorations(false)
                .transparent(true)
                .visible(false)
                .skip_taskbar(true)
                .focused(false)
        })
        .collection_behavior(
            CollectionBehavior::new()
                .can_join_all_spaces()
                .full_screen_auxiliary()
                .stationary(),
        )
        .transparent(true)
        .has_shadow(false)
        .ignores_mouse_events(true)
        .hides_on_deactivate(false)
        .no_activate(true)
        .build()?;
    Ok(())
}

/// Shows at the mouse cursor that an Extraction is running.
pub fn working(app: &AppHandle) {
    GENERATION.fetch_add(1, Ordering::Relaxed);
    let _ = app.emit_to(LABEL, "indicator", Show::Working);
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        let Ok(panel) = handle.get_webview_panel(LABEL) else {
            return;
        };
        if let Some(window) = handle.get_webview_window(LABEL) {
            place(&handle, &window);
            if let Some(shape) = *WORKING.lock().unwrap() {
                glass::capsule(&window, shape.x, shape.y, shape.width, shape.height);
            }
        }
        panel.order_front_regardless();
    });
}

/// Shows how the Extraction ended, then leaves. `text` is the Extracted Text, if there is any;
/// only its first words are shown, and nothing of it is logged.
pub fn ended(app: &AppHandle, how: Ended, text: Option<&str>) {
    let generation = GENERATION.fetch_add(1, Ordering::Relaxed) + 1;
    let _ = app.emit_to(
        LABEL,
        "indicator",
        Show::Ended {
            how,
            preview: text.map(preview),
        },
    );
    let stays = match how {
        Ended::CopiedInstead | Ended::Failed => READ,
        _ => GLANCE,
    };
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(stays);
        if GENERATION.load(Ordering::Relaxed) == generation {
            hide(&app);
        }
    });
}

/// The page says where its card is, so the glass behind it has the same shape. `working` marks
/// the card for "Reading…", measured once when the page loads.
#[tauri::command]
pub fn indicator_shaped(app: AppHandle, shape: Shape, working: bool) {
    if working {
        *WORKING.lock().unwrap() = Some(shape);
    }
    if let Some(window) = app.get_webview_window(LABEL) {
        glass::capsule(&window, shape.x, shape.y, shape.width, shape.height);
    }
}

fn hide(app: &AppHandle) {
    let handle = app.clone();
    let _ = app.run_on_main_thread(move || {
        if let Ok(panel) = handle.get_webview_panel(LABEL) {
            panel.hide();
        }
    });
}

/// Just right of and below the cursor, or on its other side where the screen ends.
fn place(app: &AppHandle, window: &tauri::WebviewWindow) {
    let Ok(cursor) = app.cursor_position() else { return };
    let Some(monitor) = app.monitor_from_point(cursor.x, cursor.y).ok().flatten() else {
        return;
    };
    let scale = monitor.scale_factor();
    let cursor = cursor.to_logical::<f64>(scale);
    let area = monitor.work_area();
    let origin = area.position.to_logical::<f64>(scale);
    let size = area.size.to_logical::<f64>(scale);
    let x = beside(cursor.x, WIDTH, origin.x, origin.x + size.width);
    let y = beside(cursor.y, HEIGHT, origin.y, origin.y + size.height);
    let _ = window.set_position(LogicalPosition::new(x, y));
}

/// Where a panel `length` long starts along one axis: after the cursor, before it when that would
/// cross `end`, and never before `start`.
fn beside(cursor: f64, length: f64, start: f64, end: f64) -> f64 {
    let after = cursor + AWAY;
    let position = if after + length <= end {
        after
    } else {
        cursor - AWAY - length
    };
    position.max(start)
}

/// The first words of the Extracted Text, on one line.
fn preview(text: &str) -> String {
    let first = text
        .lines()
        .find(|line| !line.trim().is_empty())
        .unwrap_or_default()
        .trim();
    let cut: String = first.chars().take(PREVIEW).collect();
    if cut.len() < first.len() || text.lines().count() > 1 {
        format!("{}…", cut.trim_end())
    } else {
        cut
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_short_line_is_shown_whole() {
        assert_eq!(preview("Dinner at eight"), "Dinner at eight");
    }

    #[test]
    fn more_text_than_fits_ends_in_an_ellipsis() {
        assert_eq!(preview("one\ntwo"), "one…");
        let long = "word ".repeat(20);
        let shown = preview(&long);
        assert!(shown.ends_with('…'));
        assert!(shown.chars().count() <= PREVIEW + 1);
    }

    #[test]
    fn letters_of_several_bytes_are_not_cut_in_half() {
        assert_eq!(preview(&"å".repeat(60)), format!("{}…", "å".repeat(PREVIEW)));
    }

    #[test]
    fn sits_after_the_cursor_or_before_it_at_the_screens_end() {
        assert_eq!(beside(100.0, 400.0, 0.0, 1440.0), 108.0);
        assert_eq!(beside(1400.0, 400.0, 0.0, 1440.0), 992.0);
        assert_eq!(beside(100.0, 400.0, 0.0, 300.0), 0.0);
    }
}
