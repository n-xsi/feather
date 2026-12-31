//! Other devices: noticing that a phone or speaker is the one playing, and bringing playback back
//! here when asked.

use super::{Backend, News};
use crate::spotify::{Device, EngineState};
use anyhow::Result;
use std::time::{Duration, Instant};

/// Another device playing this long has taken over (see `Backend::note_elsewhere`).
const TAKEN_OVER: Duration = Duration::from_secs(3);
/// While another device plays, Spotify is asked which one it is this often, or this often after
/// it refused.
const ASK_EVERY: Duration = Duration::from_secs(15);
const ASK_AFTER_REFUSAL: Duration = Duration::from_secs(300);

/// What's known about another device being the one that plays.
#[derive(Default)]
pub(super) struct Away {
    /// Since when it has been, until that counts as a move.
    pub since: Option<Instant>,
    /// When Spotify was last asked which device it is, whether it's still answering, and
    /// whether it refused the last time.
    asked_at: Option<Instant>,
    asking: bool,
    refused: bool,
}

impl Backend {
    /// Whether Soloist is the device playing. While another device (a phone, say) is, Feather
    /// starts nothing by itself: what plays is shown, and only played here when asked.
    pub(super) fn set_active(&mut self, active: bool) {
        if self.pb.elsewhere != active {
            return;
        }
        self.pb.elsewhere = !active;
        if active {
            // Back before it counted as a move: Spotify can pass playback around for a moment
            // while starting it, and the lineup carries on.
            self.away.since = None;
            self.pb.remote = None;
            return;
        }
        log::info!("this PC isn't the device playing");
        self.away.since = Some(Instant::now());
        self.steering.fix_at = None;
        self.steering.fix_asked = false;
        self.check_device(true);
    }

    /// Ask Spotify which device is playing, while it isn't this PC: right away when `now` (unless
    /// it refused not long ago), else every `ASK_EVERY`.
    pub(super) fn check_device(&mut self, now: bool) {
        if !self.pb.elsewhere || self.away.asking || self.info.state != EngineState::Ready {
            return;
        }
        let wait = match (self.away.refused, now) {
            (true, _) => ASK_AFTER_REFUSAL,
            (_, true) => Duration::ZERO,
            _ => ASK_EVERY,
        };
        if self.away.asked_at.is_some_and(|t| t.elapsed() < wait) {
            return;
        }
        self.away.asking = true;
        self.away.asked_at = Some(Instant::now());
        let (api, tell) = (self.api.clone(), self.tell.clone());
        tokio::spawn(async move {
            // A moment for Spotify to catch up with the switch.
            if now {
                tokio::time::sleep(Duration::from_millis(800)).await;
            }
            let _ = tell.send(News::Device(api.playing_device().await));
        });
    }

    pub(super) fn on_device(&mut self, found: Result<Option<Device>>) {
        self.away.asking = false;
        let refused_before = std::mem::replace(&mut self.away.refused, found.is_err());
        match found {
            Ok(d) if self.pb.elsewhere && self.pb.remote != d => {
                self.pb.remote = d;
                self.emit_playback();
            }
            Err(e) if !refused_before => log::warn!("couldn't find out which device is playing: {e:#}"),
            _ => {}
        }
    }

    /// Called every few seconds: once another device has been playing for a while, what plays
    /// next is up to it, and Feather follows along.
    pub(super) fn note_elsewhere(&mut self) {
        if self.away.since.is_none_or(|t| t.elapsed() < TAKEN_OVER) {
            return;
        }
        self.away.since = None;
        if self.lineup.managed {
            log::info!("playback moved to another device");
            self.lineup.release();
            self.steering.handoff = None;
            self.steering.foreign = false;
            self.emit_playback();
        }
    }

    /// Becoming the active device takes over what the other one was playing, where it was; if it
    /// was playing, it plays on here.
    pub(super) fn play_here(&mut self) {
        if self.files.on || !self.ready() {
            return;
        }
        log::info!("moving playback to this PC");
        self.engine.activate();
        if self.pb.playing {
            self.engine.play();
        }
    }
}
