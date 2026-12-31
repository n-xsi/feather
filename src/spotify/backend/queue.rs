//! Changing what plays next.

use super::Backend;
use crate::{lineup::Lineup, local, model::Track};

impl Backend {
    /// Change the lineup, and show it.
    pub(super) fn edit_lineup(&mut self, change: impl FnOnce(&mut Lineup)) {
        change(&mut self.lineup);
        self.emit_playback();
    }

    /// Add a song to the queue: at its end, or in front of everything.
    pub(super) fn enqueue(&mut self, t: Track, next: bool) {
        if !t.playable() {
            return;
        }
        let ours = self.lineup.managed || local::is_local(&t.uri);
        if !ours && !self.ready() {
            return;
        }
        self.toast(if ours && next {
            format!("\"{}\" plays next", t.name)
        } else {
            format!("Added \"{}\" to queue", t.name)
        });
        if !ours {
            // Playback belongs to another Spotify app: use Spotify's own queue.
            return self.engine.add_to_queue(&t.uri);
        }
        self.remember(&t);
        self.edit_lineup(|l| if next { l.play_next(t) } else { l.add(t) });
    }

    /// Play a song from further down the lineup now.
    pub(super) async fn jump(&mut self, to: impl FnOnce(&mut Lineup) -> Option<Track>) {
        if (self.ready() || self.files.on)
            && let Some(t) = to(&mut self.lineup)
        {
            self.start_track(t).await;
        }
    }
}
