//! Xtractor's own windows, Settings and Setup: solid, a fixed size, with the page running up under
//! the title bar so the brand column sits behind the traffic lights.

use tauri::{AppHandle, TitleBarStyle, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub fn open(
    app: &AppHandle,
    label: &str,
    page: &str,
    title: &str,
    width: f64,
    height: f64,
) -> tauri::Result<WebviewWindow> {
    WebviewWindowBuilder::new(app, label, WebviewUrl::App(page.into()))
        .title(title)
        .inner_size(width, height)
        .resizable(false)
        .maximizable(false)
        .title_bar_style(TitleBarStyle::Overlay)
        .hidden_title(true)
        // Coming back from System Settings or a file dialog, the first click must press the
        // button, not only bring the window forward.
        .accept_first_mouse(true)
        .center()
        .build()
}
