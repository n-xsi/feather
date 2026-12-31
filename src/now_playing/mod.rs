//! macOS's media controls.
//!
//! - Now Playing: Control Center, the lock screen and the menu bar show what Feather plays. The
//!   program they show is also the one that gets the media keys, and what AirPods ask for when
//!   they're squeezed, taken out or put back in.
//! - Headphones that disconnect: macOS would play on through the speakers, so Feather pauses.
//!
//! It talks to the backend directly, not through the window, so it also works while that is
//! minimized or covered (where it isn't drawn).

mod info;
mod outputs;

use crate::{
    art,
    spotify::{Cmd, Playback},
};
use block2::RcBlock;
use info::Shown;
use objc2_media_player::{
    MPChangePlaybackPositionCommandEvent, MPRemoteCommand, MPRemoteCommandCenter, MPRemoteCommandEvent,
    MPRemoteCommandHandlerStatus,
};
use outputs::Outputs;
use std::{ptr::NonNull, sync::mpsc, thread};
use tokio::sync::mpsc::UnboundedSender;

/// How big a cover to show.
const COVER_PX: u32 = 300;

/// What the thread hears about.
enum News {
    Playback(Box<Playback>),
    /// The cover at this address, once it's there.
    Cover(String, Vec<u8>),
    /// Sound outputs came, went or were switched.
    Outputs,
}

/// The backend's end: tell it what's playing.
pub struct NowPlaying {
    tx: mpsc::Sender<News>,
}

impl NowPlaying {
    pub fn start(cmds: UnboundedSender<Cmd>) -> Self {
        let (tx, rx) = mpsc::channel();
        let tell = tx.clone();
        if let Err(e) = thread::Builder::new().name("now-playing".into()).spawn(move || serve(rx, tell, cmds)) {
            log::warn!("no media controls: {e}");
        }
        Self { tx }
    }

    pub fn update(&self, pb: &Playback) {
        // The lists of what's next can be long, and aren't shown.
        let pb = Playback { queue: Vec::new(), upcoming: Vec::new(), autoplay: Vec::new(), ..pb.clone() };
        let _ = self.tx.send(News::Playback(Box::new(pb)));
    }
}

fn serve(rx: mpsc::Receiver<News>, tell: mpsc::Sender<News>, cmds: UnboundedSender<Cmd>) {
    listen(&cmds);
    let mut outputs = Outputs::watch(tell.clone());
    let mut shown = Shown::default();
    let mut now = Playback::default();
    while let Ok(news) = rx.recv() {
        match news {
            News::Playback(pb) => {
                now = *pb;
                if let Some(url) = shown.update(&now) {
                    fetch(url, tell.clone());
                }
            }
            News::Cover(url, bytes) => shown.cover(&url, &bytes, &now),
            News::Outputs => {
                // What plays on another device doesn't go through this Mac's headphones.
                if outputs.lost_headphones() && now.playing && !now.elsewhere {
                    log::info!("headphones disconnected: pausing");
                    let _ = cmds.send(Cmd::SetPlaying(false));
                }
            }
        }
    }
}

/// Loads a cover without holding up the controls.
fn fetch(url: String, tell: mpsc::Sender<News>) {
    let load = move || match art::original(&url) {
        Ok(bytes) => _ = tell.send(News::Cover(url, bytes)),
        Err(e) => log::warn!("no cover for the media controls: {e}"),
    };
    let _ = thread::Builder::new().name("now-playing-cover".into()).spawn(load);
}

/// Passes on what the media keys, Control Center and headphones ask for.
fn listen(cmds: &UnboundedSender<Cmd>) {
    // Safety: the shared command center lives as long as the program, and keeps the handlers.
    unsafe {
        let center = MPRemoteCommandCenter::sharedCommandCenter();
        on(&center.togglePlayPauseCommand(), cmds, |_| Some(Cmd::TogglePause));
        on(&center.playCommand(), cmds, |_| Some(Cmd::SetPlaying(true)));
        on(&center.pauseCommand(), cmds, |_| Some(Cmd::SetPlaying(false)));
        on(&center.stopCommand(), cmds, |_| Some(Cmd::SetPlaying(false)));
        on(&center.nextTrackCommand(), cmds, |_| Some(Cmd::Next));
        on(&center.previousTrackCommand(), cmds, |_| Some(Cmd::Prev));
        on(&center.changePlaybackPositionCommand(), cmds, |e| {
            let to = e.downcast_ref::<MPChangePlaybackPositionCommandEvent>()?;
            Some(Cmd::Seek((to.positionTime().max(0.0) * 1000.0) as u64))
        });
    }
}

fn on(
    command: &MPRemoteCommand,
    cmds: &UnboundedSender<Cmd>,
    asks: impl Fn(&MPRemoteCommandEvent) -> Option<Cmd> + 'static,
) {
    let cmds = cmds.clone();
    let handler = RcBlock::new(move |event: NonNull<MPRemoteCommandEvent>| {
        // Safety: macOS hands over a valid event for the length of the call.
        match asks(unsafe { event.as_ref() }) {
            Some(c) => {
                log::debug!("a media control was used");
                let _ = cmds.send(c);
                MPRemoteCommandHandlerStatus::Success
            }
            None => MPRemoteCommandHandlerStatus::CommandFailed,
        }
    });
    // Safety: the handler takes and returns what the command says, and may run on any thread.
    unsafe {
        command.setEnabled(true);
        command.addTargetWithHandler(&handler);
    }
}
