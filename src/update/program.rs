//! The program's own file: where it is, whether an update may replace it, and starting it again.

use crate::config;
use anyhow::Result;
use std::{io, path::PathBuf, process::Command, sync::OnceLock};

/// Command-line flag a restarted Feather gets: wait for this process id to exit first.
const WAIT_FLAG: &str = "--wait-for";

/// Where this program was started from. Asking again after an update gives the wrong answer on
/// Linux: it follows the running file, by then renamed to `feather-player.old`.
static EXE: OnceLock<PathBuf> = OnceLock::new();

/// Called first thing in `main`, before anything can be renamed.
pub fn remember_exe() {
    let _ = exe();
}

pub(super) fn exe() -> io::Result<PathBuf> {
    if let Some(p) = EXE.get() {
        return Ok(p.clone());
    }
    let p = std::env::current_exe()?;
    Ok(EXE.get_or_init(|| p).clone())
}

/// The app this program is in (`Feather.app/Contents/MacOS/Feather`), which an update replaces whole.
#[cfg(target_os = "macos")]
pub(super) fn bundle() -> Option<PathBuf> {
    let app = exe().ok()?.ancestors().nth(3)?.to_owned();
    app.extension().is_some_and(|e| e == "app").then_some(app)
}

#[cfg(target_os = "macos")]
pub fn in_app_bundle() -> bool {
    bundle().is_some()
}

/// Start the (new) program and let this one close. The new process waits for this one to exit,
/// so the two never run Spotify's player at the same time.
pub fn restart() -> Result<()> {
    let mut start = Command::new(exe()?);
    // macOS starts apps itself, so that they're not part of whatever started them.
    #[cfg(target_os = "macos")]
    if let Some(app) = bundle() {
        start = Command::new("open");
        start.arg("-n").arg(app).arg("--args");
    }
    start.arg(WAIT_FLAG).arg(std::process::id().to_string()).spawn()?;
    Ok(())
}

/// Called at startup with the command-line arguments: after a restart, wait (up to 15 s) for
/// the previous process to exit.
pub fn wait_for_previous(args: &[String]) {
    let after_flag = args.iter().skip_while(|a| *a != WAIT_FLAG).nth(1);
    if let Some(pid) = after_flag.and_then(|a| a.parse().ok()) {
        wait_for_exit(pid);
    }
}

#[cfg(windows)]
fn wait_for_exit(pid: u32) {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
    };
    // Safety: the handle is checked, and closed after its only use.
    unsafe {
        let h = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if !h.is_null() {
            WaitForSingleObject(h, 15_000);
            CloseHandle(h);
        }
    }
}

#[cfg(not(windows))]
fn wait_for_exit(pid: u32) {
    use std::time::{Duration, Instant};
    // Safety: signal 0 only asks whether the process is there.
    #[cfg(target_os = "macos")]
    let running = || unsafe { libc::kill(pid as i32, 0) == 0 };
    #[cfg(not(target_os = "macos"))]
    let running = || PathBuf::from(format!("/proc/{pid}")).exists();
    let until = Instant::now() + Duration::from_secs(15);
    while running() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Why this copy can't update itself, if it can't.
pub(super) fn cannot_update() -> Option<&'static str> {
    if config::is_preview() {
        return Some("Updates are off in preview mode.");
    }
    if cfg!(debug_assertions) {
        return Some("Updates are off in debug builds.");
    }
    let exe = exe().ok()?;
    // Built from a source checkout: updating would overwrite the developer's own build.
    if exe.ancestors().skip(1).any(|d| d.join("Cargo.toml").is_file()) {
        return Some("This copy was built from source; update it with git.");
    }
    #[cfg(target_os = "macos")]
    {
        if bundle().is_none() {
            return Some("Only Feather.app can update itself.");
        }
        // macOS runs a downloaded app from a read-only copy until it has been moved.
        if exe.components().any(|c| c.as_os_str() == "AppTranslocation") {
            return Some("Move Feather to your Applications folder to get updates.");
        }
    }
    // Installed by a package manager (the AUR package, say), which then does the updating.
    if cfg!(not(windows)) && (exe.starts_with("/usr") || exe.starts_with("/opt")) {
        return Some("Feather was installed by your package manager; it updates Feather too.");
    }
    None
}
