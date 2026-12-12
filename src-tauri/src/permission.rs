//! macOS's Screen Recording permission, without which a Screenshot shows only the desktop.

#[link(name = "CoreGraphics", kind = "framework")]
extern "C" {
    fn CGPreflightScreenCaptureAccess() -> bool;
    fn CGRequestScreenCaptureAccess() -> bool;
}

/// Whether Xtractor may see other apps' windows.
pub fn granted() -> bool {
    unsafe { CGPreflightScreenCaptureAccess() }
}

/// Asks for the permission: macOS shows its own prompt the first time, and lists Xtractor under
/// Privacy & Security → Screen & System Audio Recording.
pub fn request() -> bool {
    unsafe { CGRequestScreenCaptureAccess() }
}
