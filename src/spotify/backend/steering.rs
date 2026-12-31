//! Keeping Spotify on the lineup: it plays through the list it was given last, so when that no
//! longer matches ours, it has to be told before the current song ends.

use super::Backend;
use crate::{local, spotify::Repeat};
use std::time::{Duration, Instant};

/// How long before a song ends our next one is put in Spotify's queue.
const HANDOFF_MS: u64 = 10_000;
/// How long before a song ends to switch over ourselves, just before Spotify would play its own
/// next.
const SWITCH_MS: u64 = 700;

#[derive(Default)]
pub(super) struct Steering {
    /// When set, re-send the lineup at this time (Spotify drifted off it).
    pub fix_at: Option<Instant>,
    /// Soloist was asked whether it's still the device playing before the lineup is re-sent:
    /// another device taking over also looks like Spotify drifting off it.
    pub fix_asked: bool,
    /// Our next track, put in Spotify's queue so it follows the current one without a gap.
    pub handoff: Option<String>,
    /// The current track isn't part of the lineup (autoplay or another app).
    pub foreign: bool,
    /// Old entries in Spotify's own queue (Feather never adds there); cleared on the next play.
    pub stale: usize,
}

impl Backend {
    /// When the run loop should wake up for lineup work.
    pub(super) fn next_wake(&self) -> Instant {
        let far = Instant::now() + Duration::from_secs(3600);
        if self.files.on {
            return far;
        }
        if let Some(t) = self.steering.fix_at {
            return t;
        }
        if !self.pb.playing || self.pb.loading || self.pb.repeat == Repeat::One || !self.lineup.needs_sync() {
            return far;
        }
        let Some(left) = self.time_left() else { return far };
        // Hand our next track to Spotify's queue a little before the end; if that can't be done
        // (or it went stale), switch over ourselves.
        let hand_over = self.handoff_target().is_some() && self.steering.handoff.is_none();
        let before = if hand_over { HANDOFF_MS } else { SWITCH_MS };
        Instant::now() + Duration::from_millis(left.saturating_sub(before))
    }

    pub(super) async fn on_wake(&mut self) {
        if self.files.on {
            return;
        }
        if self.steering.fix_at.take().is_some() {
            return self.return_to_lineup().await;
        }
        let Some(left) = self.time_left() else { return };
        if !self.pb.playing || self.pb.elsewhere || !self.lineup.needs_sync() {
            return;
        }
        let target = self.handoff_target();
        if self.steering.handoff.is_none() && left <= HANDOFF_MS + 500 {
            if let Some(uri) = target {
                log::info!("handing {uri} to Spotify's queue");
                self.engine.add_to_queue(&uri);
                self.steering.handoff = Some(uri);
                return;
            }
        } else if self.steering.handoff.is_some() && self.steering.handoff == target {
            // It still matches the lineup, so it will play by itself.
            return;
        }
        if left <= SWITCH_MS + 200 {
            self.switch_over().await;
        }
    }

    /// Spotify played something we didn't send.
    async fn return_to_lineup(&mut self) {
        let asked = std::mem::take(&mut self.steering.fix_asked);
        if !self.lineup.managed || !self.steering.foreign || self.pb.elsewhere {
            return;
        }
        if !asked {
            // Ask Soloist first, then decide when it answers (see `on_playback_state`).
            self.steering.fix_asked = true;
            return self.engine.get_state();
        }
        if let Some(t) = self.lineup.advance() {
            self.start_track(t).await;
        }
    }

    /// The song is about to end and Spotify doesn't have our next one.
    async fn switch_over(&mut self) {
        match self.lineup.advance() {
            Some(t) => {
                log::info!("queue changed: continuing with \"{}\"", t.name);
                self.start_track(t).await;
            }
            // Nothing left of ours. Radio picks may still be on their way (they start the
            // next song when they arrive); otherwise let Spotify carry on.
            None if self.lineup.radio && self.radio.busy => {}
            None => self.engine.skip_next(),
        }
    }

    /// How much of the current song is left (ms), if its length is known.
    fn time_left(&self) -> Option<u64> {
        let length = self.pb.track.as_ref()?.duration_ms;
        (length > 0).then(|| length.saturating_sub(self.pb.position_now()))
    }

    /// The track to hand to Spotify's queue before the current one ends: our next one, unless
    /// it's a local file (those are played by Feather itself).
    fn handoff_target(&self) -> Option<String> {
        if !self.lineup.managed || self.pb.repeat == Repeat::One {
            return None;
        }
        self.lineup.upcoming().next().map(|t| t.uri.clone()).filter(|u| !local::is_local(u))
    }
}
