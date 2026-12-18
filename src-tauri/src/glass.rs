//! Liquid Glass, macOS 26's own material, behind the Indicator's capsule. On an older macOS there
//! is none, and the capsule draws its own surface.

use objc2::rc::Retained;
use objc2::runtime::{AnyClass, NSObjectProtocol};
use objc2::MainThreadMarker;
use objc2_app_kit::{NSGlassEffectView, NSView, NSWindow, NSWindowOrderingMode};
use objc2_foundation::{NSPoint, NSRect, NSSize};
use tauri::WebviewWindow;

/// Whether this macOS has Liquid Glass.
pub fn available() -> bool {
    AnyClass::get(c"NSGlassEffectView").is_some()
}

#[tauri::command]
pub fn has_glass() -> bool {
    available()
}

/// Shapes a capsule of glass behind part of a window's page. The rectangle is measured from the
/// page's top left corner, as web pages do. Safe to call from any thread.
pub fn capsule(window: &WebviewWindow, x: f64, y: f64, width: f64, height: f64) {
    if !available() {
        return;
    }
    on_main(window, move |window| {
        let Some((mtm, host)) = host(window) else { return };
        let glass = find(&host.parent).unwrap_or_else(|| {
            log::info!("Liquid Glass behind the {} window", window.label());
            let glass = NSGlassEffectView::new(mtm);
            host.parent
                .addSubview_positioned_relativeTo(&glass, NSWindowOrderingMode::Below, host.page.as_deref());
            glass
        });
        // AppKit measures from the bottom left.
        let from_bottom = host.parent.bounds().size.height - y - height;
        glass.setFrame(NSRect::new(NSPoint::new(x, from_bottom), NSSize::new(width, height)));
        glass.setCornerRadius(height / 2.0);
    });
}

/// Runs `work` on the main thread: at once when already there, so glass shaped just before a
/// window shows is in place when it does.
fn on_main(window: &WebviewWindow, work: impl FnOnce(&WebviewWindow) + Send + 'static) {
    if MainThreadMarker::new().is_some() {
        return work(window);
    }
    let handle = window.clone();
    if let Err(err) = window.run_on_main_thread(move || work(&handle)) {
        log::error!("could not reach the main thread: {err}");
    }
}

/// Where the glass goes: the view holding the page, and the page's own view when the glass must
/// be slipped in underneath it.
struct Host {
    parent: Retained<NSView>,
    page: Option<Retained<NSView>>,
}

fn host(window: &WebviewWindow) -> Option<(MainThreadMarker, Host)> {
    let mtm = MainThreadMarker::new()?;
    let ns_window = unsafe { (window.ns_window().ok()? as *mut NSWindow).as_ref() }?;
    let content = ns_window.contentView()?;
    // The page is either the window's content view itself or a view inside it.
    let is_page = AnyClass::get(c"WKWebView").is_some_and(|web| content.isKindOfClass(web));
    let host = if is_page {
        Host {
            parent: unsafe { content.superview() }?,
            page: Some(content),
        }
    } else {
        Host {
            parent: content,
            page: None,
        }
    };
    Some((mtm, host))
}

fn find(parent: &NSView) -> Option<Retained<NSGlassEffectView>> {
    parent
        .subviews()
        .iter()
        .find_map(|view| view.downcast::<NSGlassEffectView>().ok())
}
