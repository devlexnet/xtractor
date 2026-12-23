//! Updates (SPEC: Distribution). When the user has turned it on, Xtractor asks GitHub once a day
//! which release is the newest, and the Tray menu offers it when it is newer than this one.
//! Choosing it runs the same script as the install command, which checks the maker's signature,
//! replaces this copy and opens the new one.
//!
//! This is the only time Xtractor uses the network. The question carries nothing about the user.

use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Manager};

use crate::settings::Store;
use crate::{temp, tray};

/// Answers with a redirect to the newest release's page, whose address ends in its version.
const NEWEST: &str = "https://github.com/devlexnet/xtractor/releases/latest";
const INSTALL: &str = include_str!("../../site/install.sh");

/// After launch, so it does not compete with Setup or the first Capture.
const FIRST: Duration = Duration::from_secs(60);
const EVERY: Duration = Duration::from_secs(24 * 60 * 60);

static INSTALLING: AtomicBool = AtomicBool::new(false);

type Version = (u32, u32, u32);

/// Checks now and then, for as long as Xtractor runs. Builds under development never do.
pub fn start(app: &AppHandle) {
    if cfg!(debug_assertions) {
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        std::thread::sleep(FIRST);
        loop {
            check(&app);
            std::thread::sleep(EVERY);
        }
    });
}

/// Checks at once: the user just turned it on.
pub fn check_now(app: &AppHandle) {
    let app = app.clone();
    std::thread::spawn(move || check(&app));
}

fn check(app: &AppHandle) {
    let settings = app.state::<Store>().get();
    if !settings.set_up || !settings.check_updates || INSTALLING.load(Ordering::SeqCst) {
        return;
    }
    match newest() {
        Ok(Some(newest)) if Some(newest) > version(env!("CARGO_PKG_VERSION")) => {
            let (major, minor, patch) = newest;
            log::info!("Updates: {major}.{minor}.{patch} is available");
            tray::offer_update(app, &format!("Update to Xtractor {major}.{minor}.{patch}"));
        }
        Ok(_) => log::info!("Updates: this is the newest version"),
        // Offline, for one: it asks again tomorrow, and the user is not bothered.
        Err(err) => log::warn!("Updates: could not ask GitHub: {err}"),
    }
}

/// The newest release's version; `None` when there is no release.
fn newest() -> Result<Option<Version>, String> {
    let answer = Command::new("/usr/bin/curl")
        .args([
            "-fsSI",
            "--max-time",
            "20",
            "-o",
            "/dev/null",
            "-w",
            "%{redirect_url}",
            NEWEST,
        ])
        .output()
        .map_err(|err| err.to_string())?;
    if !answer.status.success() {
        return Err(String::from_utf8_lossy(&answer.stderr).trim().to_string());
    }
    Ok(released(&String::from_utf8_lossy(&answer.stdout)))
}

/// The version in the address of a release's page, as in `…/releases/tag/v0.2.0`.
fn released(address: &str) -> Option<Version> {
    version(address.trim().rsplit_once("/tag/v")?.1)
}

fn version(text: &str) -> Option<Version> {
    let mut parts = text.split('.').map(|part| part.parse().ok());
    let version = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some(version)
}

/// The Tray's Update item: replaces this copy with the newest release. When it works, the script
/// ends this Xtractor and opens the new one.
pub fn install(app: &AppHandle) {
    if INSTALLING.swap(true, Ordering::SeqCst) {
        return;
    }
    tray::updating(app);
    let app = app.clone();
    std::thread::spawn(move || {
        if let Err(err) = run_script() {
            log::error!("Updates: {err}");
            tray::offer_update(&app, "The update did not work. Try again");
        }
        INSTALLING.store(false, Ordering::SeqCst);
    });
}

fn run_script() -> Result<(), String> {
    let said = temp::folder("update")
        .map_err(|err| err.to_string())?
        .join("update.log");
    let log = std::fs::File::create(&said).map_err(|err| err.to_string())?;
    let mut script = Command::new("/bin/bash");
    script
        .args(["-c", INSTALL])
        .env_remove("XTRACTOR_URL")
        .env_remove("XTRACTOR_OPEN")
        .env_remove("XTRACTOR_DIR")
        .stdin(Stdio::null())
        .stdout(log.try_clone().map_err(|err| err.to_string())?)
        .stderr(log)
        // The script outlives this Xtractor, which it ends. In a group of its own it is not ended
        // with it, as macOS does to what an app started at login leaves behind.
        .process_group(0);
    // The copy that is running is the one to replace.
    if let Some(folder) = std::env::current_exe().ok().as_deref().and_then(installed_in) {
        script.env("XTRACTOR_DIR", folder);
    }
    let ended = script.status().map_err(|err| err.to_string())?;
    if ended.success() {
        return Ok(());
    }
    let said = std::fs::read_to_string(&said).unwrap_or_default();
    Err(said.lines().last().unwrap_or("the script ended early").to_string())
}

/// The folder holding the Xtractor.app that `program` is inside of.
fn installed_in(program: &Path) -> Option<PathBuf> {
    program
        .ancestors()
        .find(|part| part.file_name().is_some_and(|name| name == "Xtractor.app"))
        .and_then(Path::parent)
        .map(Path::to_path_buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_version_in_a_releases_address() {
        let address = "https://github.com/devlexnet/xtractor/releases/tag/v0.12.3";
        assert_eq!(released(address), Some((0, 12, 3)));
    }

    #[test]
    fn no_release_is_no_version() {
        assert_eq!(released("https://github.com/devlexnet/xtractor/releases"), None);
        assert_eq!(released(""), None);
        assert_eq!(released("https://github.com/x/releases/tag/v1.2.3-beta"), None);
    }

    #[test]
    fn versions_are_compared_as_numbers() {
        assert!(version("0.10.0") > version("0.9.9"));
        assert!(version(env!("CARGO_PKG_VERSION")).is_some());
    }

    #[test]
    fn finds_the_folder_the_running_copy_is_in() {
        let program = Path::new("/Users/someone/Applications/Xtractor.app/Contents/MacOS/xtractor");
        assert_eq!(installed_in(program), Some("/Users/someone/Applications".into()));
        assert_eq!(installed_in(Path::new("/src/target/debug/xtractor")), None);
    }
}
