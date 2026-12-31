//! What's playing, for other programs to see and control.

use super::state::{loop_status, metadata, micros, status, track_id};
use crate::spotify::{Cmd, Playback, Repeat};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};
use tokio::sync::mpsc::UnboundedSender;
use zbus::{
    fdo,
    zvariant::{ObjectPath, OwnedValue},
};

/// `org.mpris.MediaPlayer2.Player`: what's playing.
pub(super) struct Player {
    pub cmds: UnboundedSender<Cmd>,
    pub now: Arc<Mutex<Playback>>,
}

impl Player {
    fn send(&self, c: Cmd) {
        let _ = self.cmds.send(c);
    }
    fn read<T>(&self, f: impl FnOnce(&Playback) -> T) -> T {
        f(&self.now.lock().unwrap())
    }
    fn has_track(&self) -> bool {
        self.read(|p| p.track.is_some())
    }
}

#[zbus::interface(name = "org.mpris.MediaPlayer2.Player")]
impl Player {
    fn next(&self) {
        self.send(Cmd::Next);
    }
    fn previous(&self) {
        self.send(Cmd::Prev);
    }
    fn play_pause(&self) {
        self.send(Cmd::TogglePause);
    }
    fn play(&self) {
        self.send(Cmd::SetPlaying(true));
    }
    fn pause(&self) {
        self.send(Cmd::SetPlaying(false));
    }
    fn stop(&self) {
        self.send(Cmd::SetPlaying(false));
    }
    /// Seek by `offset` microseconds. Past the end means the next song.
    fn seek(&self, offset: i64) {
        let Some((at, len)) = self.read(|p| p.track.as_ref().map(|t| (p.position_now(), t.duration_ms))) else {
            return;
        };
        let to = at.saturating_add_signed(offset / 1000);
        self.send(if len > 0 && to >= len { Cmd::Next } else { Cmd::Seek(to) });
    }
    /// Seek to `position` microseconds, unless another song has started since or it's out of range.
    fn set_position(&self, track: ObjectPath<'_>, position: i64) {
        let Ok(us) = u64::try_from(position) else { return };
        let fits =
            self.read(|p| p.track.as_ref().is_some_and(|t| track_id(Some(t)) == track && us / 1000 <= t.duration_ms));
        if fits {
            self.send(Cmd::Seek(us / 1000));
        }
    }
    fn open_uri(&self, _uri: &str) -> fdo::Result<()> {
        Err(fdo::Error::NotSupported("Feather doesn't open links".into()))
    }

    #[zbus(property)]
    fn playback_status(&self) -> &'static str {
        self.read(status)
    }
    #[zbus(property)]
    fn loop_status(&self) -> &'static str {
        self.read(|p| loop_status(p.repeat))
    }
    #[zbus(property)]
    fn set_loop_status(&self, s: String) {
        let r = match s.as_str() {
            "Track" => Repeat::One,
            "Playlist" => Repeat::All,
            _ => Repeat::Off,
        };
        self.send(Cmd::Repeat(r));
    }
    #[zbus(property)]
    fn shuffle(&self) -> bool {
        self.read(|p| p.shuffle)
    }
    #[zbus(property)]
    fn set_shuffle(&self, on: bool) {
        self.send(Cmd::Shuffle(on));
    }
    #[zbus(property)]
    fn volume(&self) -> f64 {
        self.read(|p| p.volume.into())
    }
    #[zbus(property)]
    fn set_volume(&self, v: f64) {
        self.send(Cmd::Volume(v.clamp(0.0, 1.0) as f32));
    }
    #[zbus(property)]
    fn metadata(&self) -> HashMap<String, OwnedValue> {
        let m = self.read(|p| metadata(p.track.as_ref()));
        m.into_iter().filter_map(|(k, v)| Some((k, OwnedValue::try_from(v).ok()?))).collect()
    }
    #[zbus(property(emits_changed_signal = "false"))]
    fn position(&self) -> i64 {
        self.read(|p| micros(p.position_now()))
    }
    #[zbus(property)]
    fn rate(&self) -> f64 {
        1.0
    }
    #[zbus(property)]
    fn set_rate(&self, _rate: f64) {}
    #[zbus(property)]
    fn minimum_rate(&self) -> f64 {
        1.0
    }
    #[zbus(property)]
    fn maximum_rate(&self) -> f64 {
        1.0
    }
    #[zbus(property)]
    fn can_go_next(&self) -> bool {
        self.has_track()
    }
    #[zbus(property)]
    fn can_go_previous(&self) -> bool {
        self.has_track()
    }
    #[zbus(property)]
    fn can_play(&self) -> bool {
        self.has_track()
    }
    #[zbus(property)]
    fn can_pause(&self) -> bool {
        self.has_track()
    }
    #[zbus(property)]
    fn can_seek(&self) -> bool {
        self.has_track()
    }
    #[zbus(property(emits_changed_signal = "const"))]
    fn can_control(&self) -> bool {
        true
    }
}
