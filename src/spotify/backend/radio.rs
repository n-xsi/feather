//! Keeping a song that was started on its own going.

use super::{Backend, News};
use crate::model::Track;

/// Radio is topped up when fewer songs than this are left.
const MIN_LEFT: usize = 5;

#[derive(Default)]
pub(super) struct Radio {
    /// Counts lineups started, so late songs for an old one are dropped.
    batch: u64,
    /// Songs are being picked.
    pub busy: bool,
    /// Spotify's autoplay suggestions from the last queue report.
    pub suggested: Vec<Track>,
}

impl Radio {
    pub fn new_batch(&mut self) {
        self.batch += 1;
        self.busy = false;
    }
}

impl Backend {
    /// For a song started on its own, keep a few songs lined up after it. Spotify's own autoplay
    /// suggestions are used when it has them; otherwise Feather picks (see `Api::radio`).
    /// Spotify's autoplay can't be relied on: it's off for some accounts and never starts after a
    /// plain list of songs on others.
    pub(super) fn top_up_radio(&mut self) {
        let on = self.settings.radio && self.lineup.radio && self.lineup.managed;
        if !on || self.radio.busy || self.lineup.left() >= MIN_LEFT {
            return;
        }
        let Some(seed) = self.pb.track.clone().filter(|t| !t.id.is_empty()) else { return };
        let had = self.lineup.all_uris();
        let suggested: Vec<Track> = self.radio.suggested.iter().filter(|t| !had.contains(&t.uri)).cloned().collect();
        if suggested.len() >= 3 {
            log::info!("radio: adding {} of Spotify's autoplay suggestions", suggested.len());
            return self.edit_lineup(|l| l.extend(suggested));
        }
        self.radio.busy = true;
        let (batch, tell) = (self.radio.batch, self.tell.clone());
        self.spawn_quiet(move |a| async move {
            let _ = tell.send(News::Radio(batch, a.radio(&seed, &had).await));
            Ok(())
        });
    }

    pub(super) async fn on_radio(&mut self, batch: u64, tracks: Vec<Track>) {
        if batch != self.radio.batch {
            return;
        }
        self.radio.busy = false;
        log::info!("radio: adding {} songs", tracks.len());
        let stopped = self.idle && !self.files.on;
        if tracks.is_empty() {
            // Nothing found: leave it to Spotify's autoplay, if it has anything.
            if stopped {
                self.engine.skip_next();
            }
            return;
        }
        for t in &tracks {
            self.remember(t);
        }
        self.edit_lineup(|l| l.extend(tracks));
        // The song already ended while these were being picked: carry on (unless another device
        // has taken over since).
        if stopped
            && !self.pb.elsewhere
            && let Some(t) = self.lineup.advance()
        {
            self.start_track(t).await;
        }
    }
}
