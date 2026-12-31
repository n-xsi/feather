//! The player's buttons.

use super::Backend;
use crate::{local::PlayerCmd, spotify::Repeat};

/// "Previous" goes back to the start of the song when more than this has played.
const RESTART_MS: u64 = 3000;

impl Backend {
    pub(super) async fn toggle_pause(&mut self) {
        if self.files.on {
            return self.toggle_file().await;
        }
        if self.pb.track.is_none() || !self.ready() {
            return;
        }
        if self.pb.playing {
            self.engine.pause();
            self.pb.pause();
        } else {
            self.engine.play();
            self.pb.resume();
        }
        self.emit_playback();
    }

    pub(super) async fn next(&mut self) {
        if self.files.on {
            return match self.lineup.advance() {
                Some(t) => self.start_track(t).await,
                None => {
                    self.files.send(PlayerCmd::Stop);
                    self.files_are_done();
                }
            };
        }
        if !self.ready() {
            return;
        }
        // If Spotify's list is out of date, go to our next track directly.
        if self.lineup.managed
            && self.lineup.needs_sync()
            && let Some(t) = self.lineup.advance()
        {
            return self.start_track(t).await;
        }
        self.engine.skip_next();
    }

    pub(super) async fn prev(&mut self) {
        let restart = self.pb.position_now() > RESTART_MS;
        if self.files.on {
            return match if restart { None } else { self.lineup.back() } {
                Some(t) => self.start_track(t).await,
                None => self.seek(0),
            };
        }
        if !self.ready() {
            return;
        }
        if restart {
            self.engine.seek(0);
            self.pb.set_position(0);
            self.emit_playback();
        } else if self.lineup.managed && !self.steering.foreign {
            match self.lineup.back() {
                Some(t) => self.start_track(t).await,
                None => _ = self.engine.seek(0),
            }
        } else {
            self.engine.skip_prev();
        }
    }

    pub(super) fn seek(&mut self, ms: u64) {
        if self.files.on {
            self.files.send(PlayerCmd::Seek(ms));
        } else if !self.engine.seek(ms) {
            return;
        }
        self.pb.set_position(ms);
        self.emit_playback();
    }

    pub(super) fn volume_percent(&self) -> u32 {
        (self.pb.volume * 100.0).round() as u32
    }

    pub(super) fn set_volume(&mut self, v: f32) {
        self.pb.volume = v.clamp(0.0, 1.0);
        self.settings.volume = self.pb.volume;
        self.engine.set_volume(self.volume_percent());
        self.files.send(PlayerCmd::Volume(self.pb.volume));
        self.emit_playback();
    }

    /// Reorders what's coming; the current song keeps playing.
    pub(super) fn set_shuffle(&mut self, on: bool) {
        self.settings.shuffle = on;
        self.settings.save();
        self.pb.shuffle = on;
        self.edit_lineup(|l| l.set_shuffle(on));
    }

    pub(super) fn set_repeat(&mut self, r: Repeat) {
        if self.ready() {
            self.engine.set_repeat(r != Repeat::Off, r == Repeat::One);
        } else if !self.files.on {
            return;
        }
        self.pb.repeat = r;
        self.emit_playback();
    }
}
