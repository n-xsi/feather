//! Everything that talks to Spotify, on its own thread. The UI sends `Cmd`s and gets `Ev`s.
//!
//! Data is from the Web API with the user's developer app, and from `desktop` if they connected
//! that. Sound is from `soloist`, or `local` for files.

mod api;
mod auth;
mod backend;
mod desktop;
mod edit;
mod lyrics;
mod messages;
mod playback;
mod proto;
mod similar;
mod types;

pub use api::CHECK_MAX;
pub use backend::ANY_INDEX;
pub use desktop::{ArtistExtra, Card, DesktopState, Shelf};
pub use edit::Edit;
pub use lyrics::{Lane, LyricLine, Lyrics, Word};
pub use messages::{Cmd, Ev};
pub use playback::{Device, Playback, Repeat};
pub use types::{
    ArtistPage, CacheSizes, Collection, EngineInfo, EngineState, Home, Kind, LibraryMore, SearchResults, Shortcut,
};

use backend::Backend;
use eframe::egui;
use std::sync::mpsc::{Receiver, channel};
use tokio::sync::mpsc::{UnboundedSender, unbounded_channel};

#[derive(Clone)]
pub struct Handle {
    tx: UnboundedSender<Cmd>,
}

impl Handle {
    pub fn send(&self, c: Cmd) {
        let _ = self.tx.send(c);
    }
}

/// For previews
pub fn dummy() -> (Handle, Receiver<Ev>) {
    (Handle { tx: unbounded_channel().0 }, channel().1)
}

pub fn start(ctx: egui::Context) -> (Handle, Receiver<Ev>) {
    let (tx, commands) = unbounded_channel();
    let (events_tx, events) = channel();
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    let for_controls = tx.clone();
    let work = move || {
        let rt =
            tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build().expect("tokio runtime");
        let _inside = rt.enter();
        #[cfg_attr(windows, allow(unused_mut))]
        let mut backend = Backend::new(ctx.clone(), events_tx);
        #[cfg(target_os = "linux")]
        {
            backend.controls = Some(crate::mpris::Mpris::start(for_controls, ctx.clone()));
        }
        #[cfg(target_os = "macos")]
        {
            backend.controls = Some(crate::now_playing::NowPlaying::start(for_controls));
        }
        rt.block_on(backend.run(commands));
        #[cfg(target_os = "linux")]
        if crate::mpris::quit_requested() {
            crate::mpris::finish_quit(&ctx);
        }
    };
    std::thread::Builder::new().name("feather-backend".into()).spawn(work).expect("spawn backend");
    (Handle { tx }, events)
}
