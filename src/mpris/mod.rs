//! MPRIS (media keys, `playerctl`, widgets in bars) and the single instance, both over D-Bus. Talks
//! to the backend, not the window: that isn't drawn while it's on another workspace.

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
        // skip to the latest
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
