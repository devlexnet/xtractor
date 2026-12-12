//! Marking the Region with the system's own crosshair, the one from ⌘⇧4 (SPEC: Behaviour).

use std::fs;
use std::io;
use std::path::Path;
use std::process::Command;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use crate::temp;

/// Where a Screenshot waits for the moment between the crosshair and Extraction.
const FOLDER: &str = "screenshots";

/// What the user marked.
pub struct Marked {
    /// The Screenshot, as the bytes of a PNG. Its file is already gone.
    pub screenshot: Vec<u8>,
    /// When the crosshair was asked for.
    pub requested: Instant,
    /// When the system handed the Screenshot over, just after the mouse was released.
    pub released: Instant,
}

/// Shows the crosshair and waits for the user. `None` when they pressed Esc.
pub fn mark() -> io::Result<Option<Marked>> {
    let path = temp::folder(FOLDER)?.join(format!("{}-{}.png", std::process::id(), nanos()));
    // The Screenshot is never kept: its file goes whichever way this ends.
    let _remove = Remove(&path);
    // -i: mark by hand, -s: a rectangle only, -x: no sound.
    let mut crosshair = Command::new("/usr/sbin/screencapture")
        .args(["-i", "-s", "-x", "-t", "png"])
        .arg(&path)
        .spawn()?;
    let requested = Instant::now();
    crosshair.wait()?;
    let released = Instant::now();
    match fs::read(&path) {
        Ok(screenshot) => Ok(Some(Marked {
            screenshot,
            requested,
            released,
        })),
        Err(err) if err.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(err) => Err(err),
    }
}

/// Deletes Screenshots left behind by a crash.
pub fn sweep() {
    let Ok(entries) = temp::folder(FOLDER).and_then(fs::read_dir) else {
        return;
    };
    for entry in entries.flatten() {
        if fs::remove_file(entry.path()).is_ok() {
            log::warn!("removed a Screenshot left from an earlier run");
        }
    }
}

fn nanos() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_nanos())
}

struct Remove<'a>(&'a Path);

impl Drop for Remove<'_> {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.0);
    }
}
