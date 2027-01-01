use super::{Backend, News};
use crate::model::Track;

/// Adds more when fewer are left
const MIN_LEFT: usize = 5;

#[derive(Default)]
pub(super) struct Radio {
    /// Counts lineups, so songs that come too late are dropped
    batch: u64,
    pub busy: bool,
    /// From Spotify's last queue report
    pub suggested: Vec<Track>,
}

impl Radio {
    pub fn new_batch(&mut self) {
        self.batch += 1;
        self.busy = false;
    }
}

impl Backend {
    /// Uses Spotify's suggestions if there are any, else our own (`Api::radio`). We can't rely on
    /// Spotify's autoplay: some accounts have it off, and for others it never starts after a plain
    /// list of songs.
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
            // nothing found, maybe Spotify's autoplay has something
            if stopped {
                self.engine.skip_next();
            }
            return;
        }
        for t in &tracks {
            self.remember(t);
        }
        self.edit_lineup(|l| l.extend(tracks));
        // the song ended while we were looking
        if stopped
            && !self.pb.elsewhere
            && let Some(t) = self.lineup.advance()
        {
            self.start_track(t).await;
        }
    }
}
