//! Delivering Extracted Text to its Destination: Copy, Open, or both (SPEC: Destinations).

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use chrono::{DateTime, Local};
use objc2_app_kit::NSWorkspace;
use objc2_foundation::{NSString, NSURL};
use serde::Serialize;

use crate::settings::{Destination, Settings};
use crate::{clipboard, temp};

/// Where the files Open writes live until the system clears them, unless the user chose a folder.
const FOLDER: &str = "text";

/// Where the Extracted Text ended up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Delivered {
    Copied,
    Opened,
    CopiedAndOpened,
    /// Open failed, so the text was copied and the user is told.
    CopiedInstead,
}

pub fn deliver(text: &str, settings: &Settings) -> Delivered {
    match settings.destination {
        Destination::Copy => {
            clipboard::copy(text);
            Delivered::Copied
        }
        Destination::Open => match open(text, settings) {
            Ok(()) => Delivered::Opened,
            Err(err) => {
                log::error!("Open failed, copying instead: {err}");
                clipboard::copy(text);
                Delivered::CopiedInstead
            }
        },
        // Copy first, so the text is safe whatever Open does.
        Destination::Both => {
            clipboard::copy(text);
            match open(text, settings) {
                Ok(()) => Delivered::CopiedAndOpened,
                Err(err) => {
                    log::error!("Open failed after Copy: {err}");
                    Delivered::CopiedInstead
                }
            }
        }
    }
}

/// The folder Open writes into: the one the user chose, or the temporary one. Created if missing.
pub fn text_folder(settings: &Settings) -> io::Result<PathBuf> {
    match &settings.text_folder {
        Some(chosen) => {
            fs::create_dir_all(chosen)?;
            Ok(PathBuf::from(chosen))
        }
        None => temp::folder(FOLDER),
    }
}

/// Writes the text to a new file, in the folder the user chose or the temporary one, and hands it
/// to the Reader App.
fn open(text: &str, settings: &Settings) -> io::Result<()> {
    let folder = text_folder(settings)?;
    let file = write(&folder, text, Local::now())?;
    let mut command = Command::new("/usr/bin/open");
    if let Some(reader) = &settings.reader_app {
        command.arg("-a").arg(reader);
    }
    if command.arg(&file).status()?.success() {
        Ok(())
    } else {
        Err(io::Error::other("the Reader App did not open the file"))
    }
}

/// A new file named after the time, never replacing one a Reader App may still show.
fn write(folder: &Path, text: &str, now: DateTime<Local>) -> io::Result<PathBuf> {
    let name = now.format("Xtractor %Y-%m-%d %H.%M.%S").to_string();
    for copy in 1.. {
        let path = folder.join(if copy == 1 {
            format!("{name}.txt")
        } else {
            format!("{name} {copy}.txt")
        });
        match fs::OpenOptions::new().write(true).create_new(true).open(&path) {
            Ok(mut file) => {
                file.write_all(text.as_bytes())?;
                return Ok(path);
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(err) => return Err(err),
        }
    }
    unreachable!("the loop ends by returning")
}

/// The Reader App's name as the user knows it: the app they picked, or the system's default app
/// for plain text.
pub fn reader_name(picked: Option<&str>) -> String {
    match picked {
        Some(path) => app_name(Path::new(path)),
        None => default_reader().unwrap_or_else(|| "the default app".into()),
    }
}

fn app_name(bundle: &Path) -> String {
    bundle
        .file_stem()
        .unwrap_or(bundle.as_os_str())
        .to_string_lossy()
        .into_owned()
}

/// The app macOS opens `.txt` files with.
fn default_reader() -> Option<String> {
    // macOS answers for a file, so it gets one to look at.
    let probe = temp::folder(FOLDER).ok()?.join("probe.txt");
    fs::write(&probe, "").ok()?;
    let url = NSURL::fileURLWithPath(&NSString::from_str(probe.to_str()?));
    let app = NSWorkspace::sharedWorkspace().URLForApplicationToOpenURL(&url);
    let _ = fs::remove_file(&probe);
    Some(app_name(Path::new(&app?.path()?.to_string())))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn folder(name: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("xtractor-test-{name}-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    #[test]
    fn writes_the_text_to_a_file_named_after_the_time() {
        let folder = folder("named");
        let now = Local.with_ymd_and_hms(2026, 12, 12, 9, 5, 31).unwrap();
        let path = write(&folder, "one\ntwo", now).unwrap();
        assert_eq!(path.file_name().unwrap(), "Xtractor 2026-12-12 09.05.31.txt");
        assert_eq!(fs::read_to_string(&path).unwrap(), "one\ntwo");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn two_captures_in_one_second_get_two_files() {
        let folder = folder("twice");
        let now = Local.with_ymd_and_hms(2026, 12, 12, 9, 5, 31).unwrap();
        let first = write(&folder, "first", now).unwrap();
        let second = write(&folder, "second", now).unwrap();
        assert_ne!(first, second);
        assert_eq!(second.file_name().unwrap(), "Xtractor 2026-12-12 09.05.31 2.txt");
        assert_eq!(fs::read_to_string(&first).unwrap(), "first");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn a_picked_reader_app_is_named_without_its_extension() {
        assert_eq!(
            reader_name(Some("/Applications/Visual Studio Code.app")),
            "Visual Studio Code"
        );
    }

    #[test]
    fn the_default_reader_app_has_a_name() {
        assert!(!reader_name(None).is_empty());
    }
}
