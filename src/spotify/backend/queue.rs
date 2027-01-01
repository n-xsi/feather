use super::Backend;
use crate::{lineup::Lineup, local, model::Track};

impl Backend {
    pub(super) fn edit_lineup(&mut self, change: impl FnOnce(&mut Lineup)) {
        change(&mut self.lineup);
        self.add_similar();
        self.emit_playback();
    }

    /// `next` puts it in front.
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
            // another app started this, so it has to be Spotify's queue
            return self.engine.add_to_queue(&t.uri);
        }
        self.remember(&t);
        self.edit_lineup(|l| if next { l.play_next(t) } else { l.add(t) });
    }

    pub(super) async fn jump(&mut self, to: impl FnOnce(&mut Lineup) -> Option<Track>) {
        if !self.files.on && !self.ready() {
            return;
        }
        if !self.lineup.managed {
            self.take_over();
        }
        if let Some(t) = to(&mut self.lineup) {
            self.start_track(t).await;
        }
    }

    /// What another app started becomes our list, so a song in it can be picked.
    fn take_over(&mut self) {
        let Some(now) = self.pb.track.clone() else { return };
        let key = self.pb.context.clone().unwrap_or_default();
        self.similar.cancel();
        self.lineup.take_over(&key, now, &self.pb.queue, &self.pb.upcoming, self.pb.similar);
        // it's in our queue now, and skipping it would skip on the other device
        if !self.pb.elsewhere {
            self.steering.stale = self.pb.queue.len();
        }
    }
}
