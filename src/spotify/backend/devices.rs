use super::{Backend, News};
use crate::spotify::{Device, EngineState};
use anyhow::Result;
use std::time::{Duration, Instant};

/// Spotify passes playback around for a moment while starting it, so it has to last this long.
const TAKEN_OVER: Duration = Duration::from_secs(3);
/// How often to ask which device it is
const ASK_EVERY: Duration = Duration::from_secs(15);
const ASK_AFTER_REFUSAL: Duration = Duration::from_secs(300);

#[derive(Default)]
pub(super) struct Away {
    /// Cleared after `TAKEN_OVER`
    pub since: Option<Instant>,
    asked_at: Option<Instant>,
    asking: bool,
    refused: bool,
}

impl Backend {
    /// While a phone or something else plays, we don't start anything. That would stop the music
    /// there.
    pub(super) fn set_active(&mut self, active: bool) {
        if self.pb.elsewhere != active {
            return;
        }
        self.pb.elsewhere = !active;
        if active {
            // too short, Spotify does this while starting playback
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

    /// `now` doesn't wait for `ASK_EVERY`, unless Spotify just refused.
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
            // Spotify needs a moment after a switch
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

    /// Called every few seconds. After a while the other device decides what plays, and we only
    /// show it.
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

    /// Becoming the active device also takes over the song and position.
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
