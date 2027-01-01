use crate::config;
use anyhow::Result;
use std::{io, path::PathBuf, process::Command, sync::OnceLock};

/// Followed by the process id to wait for
const WAIT_FLAG: &str = "--wait-for";

/// Remembered, because after an update Linux gives the running file's new name,
/// `feather-player.old`.
static EXE: OnceLock<PathBuf> = OnceLock::new();

/// First thing in `main`, before anything is renamed.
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

/// `Feather.app`, if we're in one
#[cfg(target_os = "macos")]
pub(super) fn bundle() -> Option<PathBuf> {
    let app = exe().ok()?.ancestors().nth(3)?.to_owned();
    app.extension().is_some_and(|e| e == "app").then_some(app)
}

#[cfg(target_os = "macos")]
pub fn in_app_bundle() -> bool {
    bundle().is_some()
}

/// The new process waits until this one is gone, so two never run Spotify's player at once.
pub fn restart() -> Result<()> {
    let mut start = Command::new(exe()?);
    // let macOS start it, or it belongs to this process
    #[cfg(target_os = "macos")]
    if let Some(app) = bundle() {
        start = Command::new("open");
        start.arg("-n").arg(app).arg("--args");
    }
    start.arg(WAIT_FLAG).arg(std::process::id().to_string()).spawn()?;
    Ok(())
}

/// After a restart, waits up to 15 s for the old process.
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
    // SAFETY: the handle is checked, and closed after its only use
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
    // SAFETY: signal 0 only asks whether the process is there
    #[cfg(target_os = "macos")]
    let running = || unsafe { libc::kill(pid as i32, 0) == 0 };
    #[cfg(not(target_os = "macos"))]
    let running = || PathBuf::from(format!("/proc/{pid}")).exists();
    let until = Instant::now() + Duration::from_secs(15);
    while running() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// The reason, if it can't
pub(super) fn cannot_update() -> Option<&'static str> {
    if config::is_preview() {
        return Some("Updates are off in preview mode.");
    }
    if cfg!(debug_assertions) {
        return Some("Updates are off in debug builds.");
    }
    let exe = exe().ok()?;
    // a build from a checkout, don't overwrite it
    if exe.ancestors().skip(1).any(|d| d.join("Cargo.toml").is_file()) {
        return Some("This copy was built from source. Update it with git.");
    }
    #[cfg(target_os = "macos")]
    {
        if bundle().is_none() {
            return Some("Only Feather.app can update itself.");
        }
        // macOS runs a downloaded app from a read-only copy until it's moved
        if exe.components().any(|c| c.as_os_str() == "AppTranslocation") {
            return Some("Move Feather to your Applications folder to get updates.");
        }
    }
    // installed by a package manager, which does the updates
    if cfg!(not(windows)) && (exe.starts_with("/usr") || exe.starts_with("/opt")) {
        return Some("Your package manager installed Feather and updates it too.");
    }
    None
}
