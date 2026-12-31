//! Feather as a program: only one of it runs, and others can ask it to show itself or to quit.

use super::{NAME, PATH};
use crate::{
    config::{self, APP_ID},
    spotify::Cmd,
};
use eframe::egui::{self, UserAttentionType, ViewportCommand};
use std::{
    collections::HashMap,
    fs::{self, File, TryLockError},
    sync::{
        Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::Duration,
};
use tokio::sync::mpsc::UnboundedSender;
use zbus::zvariant::Value;

/// Another program asked Feather to quit. The window may be hidden and unable to close itself, so
/// the backend ends the process once it has stopped the player.
static QUIT: AtomicBool = AtomicBool::new(false);

pub fn quit_requested() -> bool {
    QUIT.load(Relaxed)
}

/// Ends the process after `QUIT`, giving the window a moment to close by itself first.
pub fn finish_quit(ctx: &egui::Context) {
    ctx.send_viewport_cmd(ViewportCommand::Close);
    ctx.request_repaint();
    std::thread::sleep(Duration::from_millis(500));
    std::process::exit(0);
}

/// Makes this the only running Feather. False if there already is one, which is then asked to show
/// itself. The lock goes with the process, so a crash leaves nothing behind.
pub fn claim_single_instance() -> bool {
    static LOCK: Mutex<Option<File>> = Mutex::new(None);
    let dir = config::cache_root();
    let _ = fs::create_dir_all(&dir);
    // In a folder from before 0.6.0, the old version may be the one running: it locks this file.
    let name = if dir.ends_with("Resona") { "resona.lock" } else { "feather.lock" };
    let Ok(file) = File::options().create(true).append(true).open(dir.join(name)) else { return true };
    if let Err(TryLockError::WouldBlock) = file.try_lock() {
        if let Err(e) = show_running() {
            eprintln!("{APP_ID}: couldn't reach the running Feather: {e}");
        }
        return false;
    }
    *LOCK.lock().unwrap() = Some(file);
    true
}

/// Asks the running Feather for its window. Wayland only lets the compositor decide who gets the
/// focus, so a notification says where it went in case nothing happens.
fn show_running() -> zbus::Result<()> {
    eprintln!("{APP_ID}: already running");
    let bus = zbus::blocking::Connection::session()?;
    let raised = bus.call_method(Some(NAME), PATH, Some("org.mpris.MediaPlayer2"), "Raise", &());
    let hints: HashMap<&str, Value> = HashMap::from([("desktop-entry", Value::from(APP_ID))]);
    bus.call_method(
        Some("org.freedesktop.Notifications"),
        "/org/freedesktop/Notifications",
        Some("org.freedesktop.Notifications"),
        "Notify",
        &(
            "Feather",
            0u32,
            APP_ID,
            "Feather is already running",
            "Its window may be on another workspace.",
            Vec::<&str>::new(),
            hints,
            4000i32,
        ),
    )?;
    raised.map(|_| ())
}

/// `org.mpris.MediaPlayer2`: the program.
pub(super) struct Program {
    pub cmds: UnboundedSender<Cmd>,
    pub ctx: egui::Context,
}

#[zbus::interface(name = "org.mpris.MediaPlayer2")]
impl Program {
    fn raise(&self) {
        self.ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        self.ctx.send_viewport_cmd(ViewportCommand::Focus);
        self.ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(UserAttentionType::Informational));
        self.ctx.request_repaint();
    }
    fn quit(&self) {
        QUIT.store(true, Relaxed);
        let _ = self.cmds.send(Cmd::Quit);
    }
    #[zbus(property)]
    fn can_quit(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn can_raise(&self) -> bool {
        true
    }
    #[zbus(property)]
    fn has_track_list(&self) -> bool {
        false
    }
    #[zbus(property)]
    fn identity(&self) -> &str {
        "Feather"
    }
    #[zbus(property)]
    fn desktop_entry(&self) -> &str {
        APP_ID
    }
    #[zbus(property)]
    fn supported_uri_schemes(&self) -> Vec<String> {
        Vec::new()
    }
    #[zbus(property)]
    fn supported_mime_types(&self) -> Vec<String> {
        Vec::new()
    }
}
