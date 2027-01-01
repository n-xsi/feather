use super::{Backend, News};
use crate::model::Track;

#[derive(Default)]
pub(super) struct Similar {
    /// Counts searches, so songs that come too late are dropped
    batch: u64,
    pub busy: bool,
    /// What was playing when we last searched. Asking again before the next song won't help.
    asked_at: String,
}

impl Similar {
    /// What it finds isn't used.
    pub fn cancel(&mut self) {
        self.batch += 1;
        self.busy = false;
        self.asked_at.clear();
    }
}

impl Backend {
    /// When the music is about to end. Spotify's player may have suggestions, but usually doesn't:
    /// its autoplay never starts after a plain list of songs.
    pub(super) fn add_similar(&mut self) {
        // what another device plays isn't up to us
        if !self.settings.autoplay || self.pb.elsewhere || !self.lineup.running_low() {
            return;
        }
        if self.lineup.add_suggested() {
            log::info!("similar songs from the player");
            return self.similar.cancel();
        }
        let Some(now) = self.pb.track.as_ref().filter(|_| self.should_search()) else { return };
        let Some(seed) = self.lineup.seed() else { return };
        self.similar.asked_at = now.uri.clone();
        self.similar.busy = true;
        let (batch, tell) = (self.similar.batch, self.tell.clone());
        self.spawn_quiet(move |a| async move {
            let _ = tell.send(News::Similar(batch, a.similar(seed).await));
            Ok(())
        });
    }

    fn should_search(&self) -> bool {
        let new = self.pb.track.as_ref().is_some_and(|t| t.uri != self.similar.asked_at);
        new && !self.similar.busy && self.settings.autoplay && self.lineup.running_low()
    }

    /// Similar songs are on their way.
    pub(super) fn looking(&self) -> bool {
        self.similar.busy || self.should_search()
    }

    pub(super) async fn on_similar(&mut self, batch: u64, tracks: Vec<Track>) {
        if batch != self.similar.batch {
            return;
        }
        self.similar.busy = false;
        for t in &tracks {
            self.remember(t);
        }
        let found = !tracks.is_empty();
        self.edit_lineup(|l| l.add_similar(tracks));
        // the song ended while we were looking
        if !self.idle || self.files.on {
            return;
        }
        if !found {
            // maybe Spotify's autoplay has something
            self.engine.skip_next();
        } else if !self.pb.elsewhere
            && let Some(t) = self.lineup.advance()
        {
            self.start_track(t).await;
        }
    }
}
