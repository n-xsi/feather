//! Self-update from GitHub Releases.
//!
//! A check asks GitHub for the latest release. If it is newer, its zip is downloaded, checked
//! against the `.sha256` file published next to it, and the program (`feather.exe`, or
//! `feather-player` on Linux) is taken out of it. The running program is then renamed to
//! `feather.old.exe` / `feather-player.old` (Windows and Linux both allow renaming a running
//! program) and the new one put in its place, so the next start runs the new version. The old file
//! is deleted on the next start. On macOS the same happens to all of `Feather.app`.
//!
//! Work runs on a background thread; the UI polls `Updater::state`.

mod install;
#[cfg(windows)]
mod old_name;
mod program;
mod release;

#[cfg(target_os = "macos")]
pub use program::in_app_bundle;
pub use program::{remember_exe, restart, wait_for_previous};
pub use release::{REPO_URL, Release};

use eframe::egui;
use std::{
    sync::{Arc, Mutex},
    thread,
};

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Where every version's changes are listed.
pub const CHANGES_URL: &str = "https://feather.nxsi.dev/changelog";

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    /// Updates don't apply to this copy (a development build, or a preview).
    Disabled(&'static str),
    Idle,
    Checking,
    UpToDate,
    Available(Release),
    Downloading {
        version: String,
        done: u64,
        total: u64,
    },
    /// The new version is in place; it runs after a restart.
    Ready(String),
    Failed(String),
}

impl State {
    pub fn busy(&self) -> bool {
        matches!(self, State::Checking | State::Downloading { .. })
    }
}

#[derive(Clone)]
pub struct Updater {
    state: Arc<Mutex<State>>,
    ctx: egui::Context,
}

impl Updater {
    pub fn new(ctx: egui::Context) -> Self {
        let state = match program::cannot_update() {
            Some(why) => State::Disabled(why),
            None => {
                install::cleanup();
                #[cfg(windows)]
                old_name::replace();
                State::Idle
            }
        };
        Self { state: Arc::new(Mutex::new(state)), ctx }
    }

    pub fn state(&self) -> State {
        self.state.lock().unwrap().clone()
    }

    /// Shows a given state, for layout previews.
    pub fn preview(&self, s: State) {
        self.set(s);
    }

    fn set(&self, s: State) {
        *self.state.lock().unwrap() = s;
        self.ctx.request_repaint();
    }

    /// Look for a newer release; with `install`, download and install it straight away.
    /// Does nothing while busy, disabled, or once an update is waiting for a restart.
    pub fn check(&self, install: bool) {
        let state = self.state();
        if state.busy() || matches!(state, State::Disabled(_) | State::Ready(_)) {
            return;
        }
        self.set(State::Checking);
        self.in_background("update-check", move |me| match release::latest(VERSION) {
            Ok(Some(r)) if install => me.run_install(r),
            Ok(Some(r)) => me.set(State::Available(r)),
            Ok(None) => me.set(State::UpToDate),
            Err(e) => {
                log::warn!("update check failed: {e:#}");
                me.set(State::Failed(format!("Couldn't check for updates: {e}")));
            }
        });
    }

    /// Download and install a release found by `check`.
    pub fn install(&self) {
        if let State::Available(r) = self.state() {
            self.in_background("update-install", move |me| me.run_install(r));
        }
    }

    fn in_background(&self, name: &str, work: impl FnOnce(Self) + Send + 'static) {
        let me = self.clone();
        thread::Builder::new().name(name.into()).spawn(move || work(me)).ok();
    }

    fn run_install(&self, r: Release) {
        let version = r.version.clone();
        let progress = |done, total| self.set(State::Downloading { version: version.clone(), done, total });
        progress(0, r.size);
        match install::install(&r, progress) {
            Ok(()) => {
                log::info!("updated to {version}; it runs after a restart");
                self.set(State::Ready(version));
            }
            Err(e) => {
                log::warn!("update to {version} failed: {e:#}");
                self.set(State::Failed(format!("Couldn't install {version}: {e}")));
            }
        }
    }
}
