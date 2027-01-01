//! Spotify plays the last list it got. If ours has changed since, it has to know before the song
//! ends.

use super::Backend;
use crate::{local, spotify::Repeat};
use std::time::{Duration, Instant};

/// Our next song goes into Spotify's queue this long before the end.
const HANDOFF_MS: u64 = 10_000;
/// Just before Spotify would play its own next song
const SWITCH_MS: u64 = 700;
/// A song that isn't there by then won't come.
const START_MAX: Duration = Duration::from_secs(5);

#[derive(Default)]
pub(super) struct Steering {
    /// The song we just started, and when. Until Spotify has got to it, its reports are about the
    /// song before, or about old queue entries being skipped.
    pub starting: Option<(String, Instant)>,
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
        let ours = self.pb.playing && !self.pb.loading && !self.pb.elsewhere;
        if !ours || self.pb.repeat == Repeat::One || !self.out_of_sync() {
            return far;
        }
        let Some(left) = self.time_left() else { return far };
        // if the handoff didn't work or is out of date, switch ourselves
        let hand_over = self.handoff_target().is_some() && self.steering.handoff.is_none();
        let before = if hand_over { HANDOFF_MS } else { SWITCH_MS };
        // not right away, or this spins until the next song is there
        Instant::now() + Duration::from_millis(left.saturating_sub(before).max(50))
    }

    pub(super) async fn on_wake(&mut self) {
        if self.files.on {
            return;
        }
        if self.steering.fix_at.take().is_some() {
            return self.return_to_lineup().await;
        }
        let Some(left) = self.time_left() else { return };
        if !self.pb.playing || self.pb.elsewhere || !self.out_of_sync() {
            return;
        }
        let target = self.handoff_target();
        if self.steering.handoff.is_none() && left <= HANDOFF_MS + 500 {
            if let Some(uri) = target {
                log::info!("handing {} to Spotify's queue", self.unless_private(&uri));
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

    /// Spotify would play something else than our next song, or we couldn't tell that it did.
    pub(super) fn out_of_sync(&self) -> bool {
        let outdated = self.steering.handoff.is_some() && self.steering.handoff != self.handoff_target();
        self.lineup.managed && (outdated || self.same_again() || self.lineup.needs_sync())
    }

    /// The same song twice in a row looks like one in Spotify's reports.
    fn same_again(&self) -> bool {
        self.pb.track.as_ref().is_some_and(|t| self.lineup.same_again(&t.uri))
    }

    /// Called every few seconds.
    pub(super) fn check_start(&mut self) {
        if self.steering.starting.as_ref().is_some_and(|(_, at)| at.elapsed() > START_MAX) {
            log::warn!("the song didn't start, asking what's playing");
            self.steering.starting = None;
            self.engine.get_state();
            self.engine.get_queue();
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

    /// Spotify doesn't have our next song, so we start it.
    pub(super) async fn switch_over(&mut self) {
        match self.lineup.advance() {
            Some(t) => {
                log::info!("continuing with \"{}\"", self.unless_private(&t.name));
                self.start_track(t).await;
            }
            // similar songs are on their way and start when they're here
            None if self.similar.busy => {}
            None => {
                // Spotify still has songs that were removed from the list
                log::info!("the list is over");
                self.engine.pause();
                self.engine.seek(0);
                self.pb.pause();
                self.pb.set_position(0);
                self.emit_playback();
            }
        }
    }

    /// In ms, if the length is known
    fn time_left(&self) -> Option<u64> {
        let length = self.pb.track.as_ref()?.duration_ms;
        (length > 0).then(|| length.saturating_sub(self.pb.position_now()))
    }

    /// None if we have to start it ourselves, like a local file.
    fn handoff_target(&self) -> Option<String> {
        if !self.lineup.managed || self.pb.repeat == Repeat::One || self.same_again() {
            return None;
        }
        self.lineup.next_song().map(|t| t.uri.clone()).filter(|u| !local::is_local(u))
    }
}
