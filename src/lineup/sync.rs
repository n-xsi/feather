use super::Lineup;
use crate::model::Track;
use std::iter::once;

/// Spotify gets this many.
pub(super) const WINDOW: usize = 500;

impl Lineup {
    pub fn uris_from(&self, current: &Track) -> Vec<String> {
        let later = self.seq.iter().skip(self.pos + 1).chain(&self.seq[..self.again()]);
        once(current).chain(&self.queue).chain(later).map(|t| t.uri.clone()).take(WINDOW).collect()
    }

    pub fn sent(&mut self, uris: Vec<String>) {
        self.sent = uris;
        self.sent_pos = 0;
    }

    /// Spotify would play something else than our next song.
    pub fn needs_sync(&self) -> bool {
        if !self.managed || self.sent.is_empty() {
            return false;
        }
        // on repeat it starts over with what we sent
        let again = self.sent.first().filter(|_| self.repeat);
        let its_next = self.sent.get(self.sent_pos + 1).or(again);
        match self.next_song() {
            Some(t) => Some(&t.uri) != its_next,
            None => its_next.is_some() || !self.suggested.is_empty(),
        }
    }

    /// False if it isn't one of ours: autoplay, a leftover in Spotify's queue, or another app.
    /// `handed` if it was in Spotify's queue, which doesn't change where Spotify is in `sent`.
    pub fn on_track(&mut self, uri: &str, handed: bool) -> bool {
        if !self.managed {
            return false;
        }
        if !handed {
            self.find_sent(uri);
        }
        if self.queue.first().is_some_and(|t| t.uri == uri) {
            self.queue.remove(0);
            self.in_queue = true;
            return true;
        }
        let is = |k: &usize| self.seq.get(*k).is_some_and(|t| t.uri == uri);
        // a song can be in there twice, so the nearest first
        let near = [self.after(), Some(self.pos), self.pos.checked_sub(1)].into_iter().flatten().find(is);
        let Some(k) = near.or_else(|| self.seq.iter().position(|t| t.uri == uri)) else {
            // maybe autoplay got to it first
            self.suggested.retain(|t| t.uri != uri);
            return false;
        };
        self.go_to(k).is_some()
    }

    fn find_sent(&mut self, uri: &str) {
        let (before, after) = self.sent.split_at(self.sent.len().min(self.sent_pos + 1));
        if let Some(i) = after.iter().position(|u| u == uri) {
            self.sent_pos += 1 + i;
        } else if let Some(i) = before.iter().rposition(|u| u == uri) {
            self.sent_pos = i;
        }
    }
}
