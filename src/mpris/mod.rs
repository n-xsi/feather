//! Linux desktop integration over D-Bus.
//!
//! - MPRIS: media keys, `playerctl`, and the "now playing" widgets of bars and desktops control
//!   Feather and show what's playing. It talks to the backend directly, not through the window, so
//!   it also works while the window is hidden on another workspace (where it isn't drawn).
//! - One Feather at a time: a second one would stop the first one's Soloist, as both use the same
//!   data folder. Starting Feather again asks the running one to show itself instead.
//!
//! Without a session bus, all of this is skipped and Feather works as before.

mod player;
mod program;
mod state;
#[cfg(test)]
mod tests;

pub use program::{claim_single_instance, finish_quit, quit_requested};

use crate::spotify::{Cmd, Playback};
use eframe::egui;
use player::Player;
use program::Program;
use state::{changes, jumped, micros};
use std::{
    mem,
    sync::{Arc, Mutex, mpsc},
    thread,
};
use tokio::sync::mpsc::UnboundedSender;

const NAME: &str = "org.mpris.MediaPlayer2.feather-player";
const PATH: &str = "/org/mpris/MediaPlayer2";
const PLAYER: &str = "org.mpris.MediaPlayer2.Player";

/// The backend's end: tell it what's playing.
pub struct Mpris {
    tx: mpsc::Sender<Playback>,
}

impl Mpris {
    pub fn start(cmds: UnboundedSender<Cmd>, ctx: egui::Context) -> Self {
        let (tx, rx) = mpsc::channel();
        let spawned = thread::Builder::new().name("mpris".into()).spawn(move || {
            if let Err(e) = serve(rx, cmds, ctx) {
                log::warn!("no media controls (MPRIS): {e}");
            }
        });
        if let Err(e) = spawned {
            log::warn!("no media controls (MPRIS): {e}");
        }
        Self { tx }
    }

    pub fn update(&self, pb: &Playback) {
        let _ = self.tx.send(pb.clone());
    }
}

fn serve(rx: mpsc::Receiver<Playback>, cmds: UnboundedSender<Cmd>, ctx: egui::Context) -> zbus::Result<()> {
    let now = Arc::new(Mutex::new(Playback::default()));
    let bus = zbus::blocking::connection::Builder::session()?
        .serve_at(PATH, Program { cmds: cmds.clone(), ctx })?
        .serve_at(PATH, Player { cmds, now: now.clone() })?
        .name(NAME)?
        .build()?;
    while let Ok(mut pb) = rx.recv() {
        // Several updates often come at once; only the last one counts.
        while let Ok(newer) = rx.try_recv() {
            pb = newer;
        }
        let old = mem::replace(&mut *now.lock().unwrap(), pb.clone());
        let changed = changes(&old, &pb);
        if !changed.is_empty() {
            let body = (PLAYER, changed, Vec::<&str>::new());
            bus.emit_signal(None::<&str>, PATH, "org.freedesktop.DBus.Properties", "PropertiesChanged", &body)?;
        }
        if jumped(&old, &pb) {
            bus.emit_signal(None::<&str>, PATH, PLAYER, "Seeked", &(micros(pb.position_now()),))?;
        }
    }
    Ok(())
}
