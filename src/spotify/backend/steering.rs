//! Spotify plays the last list it got. If ours has changed since, it has to know before the song
//! ends.

use super::Backend;
use crate::{local, spotify::Repeat};
use std::time::{Duration, Instant};

/// Our next song goes into Spotify's queue this long before the end.
const HANDOFF_MS: u64 = 10_000;
/// Just before Spotify would play its own next song
const SWITCH_MS: u64 = 700;

#[derive(Default)]
pub(super) struct Steering {
    /// When to send the lineup again, if Spotify went off it
    pub fix_at: Option<Instant>,
    /// Asked Soloist if it's still the active device. Another device taking over looks the same.
    pub fix_asked: bool,
    /// Our next song, already in Spotify's queue so there's no gap
    pub handoff: Option<String>,
    /// Not one of ours (autoplay or another app)
    pub foreign: bool,
    /// Left over in Spotify's queue, skipped on the next play
    pub stale: usize,
}

impl Backend {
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
        // if the handoff didn't work or is out of date, switch ourselves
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
            // still the right one, it plays by itself
            return;
        }
        if left <= SWITCH_MS + 200 {
            self.switch_over().await;
        }
    }

    async fn return_to_lineup(&mut self) {
        let asked = std::mem::take(&mut self.steering.fix_asked);
        if !self.lineup.managed || !self.steering.foreign || self.pb.elsewhere {
            return;
        }
        if !asked {
            // continues in `on_playback_state`
            self.steering.fix_asked = true;
            return self.engine.get_state();
        }
        if let Some(t) = self.lineup.advance() {
            self.start_track(t).await;
        }
    }

    /// Spotify doesn't have our next song and this one is about to end.
    async fn switch_over(&mut self) {
        match self.lineup.advance() {
            Some(t) => {
                log::info!("queue changed: continuing with \"{}\"", t.name);
                self.start_track(t).await;
            }
            // radio songs are on their way and start when they're here
            None if self.lineup.radio && self.radio.busy => {}
            None => self.engine.skip_next(),
        }
    }

    /// In ms, if the length is known
    fn time_left(&self) -> Option<u64> {
        let length = self.pb.track.as_ref()?.duration_ms;
        (length > 0).then(|| length.saturating_sub(self.pb.position_now()))
    }

    /// None for a local file, Spotify can't play that.
    fn handoff_target(&self) -> Option<String> {
        if !self.lineup.managed || self.pb.repeat == Repeat::One {
            return None;
        }
        self.lineup.upcoming().next().map(|t| t.uri.clone()).filter(|u| !local::is_local(u))
    }
}
