use super::Lineup;
use crate::model::Track;
use std::iter::once;

/// Spotify gets this many, then more as they run out.
pub(super) const WINDOW: usize = 500;

#[derive(Debug, PartialEq, Eq)]
pub enum Change {
    /// The next one in our list, or further along
    Followed,
    Back,
    /// Autoplay, a leftover in Spotify's queue, or another app
    Foreign,
}

impl Lineup {
    pub fn uris_from(&self, current: &Track) -> Vec<String> {
        once(current.uri.clone()).chain(self.upcoming().map(|t| t.uri.clone())).take(WINDOW).collect()
    }

    pub fn sent(&mut self, uris: Vec<String>) {
        self.sent = uris;
        self.sent_pos = 0;
    }

    /// Spotify would play something else than we show.
    pub fn needs_sync(&self) -> bool {
        if !self.managed || self.sent.is_empty() {
            return false;
        }
        let ahead = self.sent.get(self.sent_pos + 1..).unwrap_or(&[]);
        let up: Vec<&str> = self.upcoming().take(64).map(|t| t.uri.as_str()).collect();
        let n = ahead.len().min(up.len());
        if ahead.iter().zip(&up).take(n).any(|(a, b)| a != b) {
            return true;
        }
        if up.len() < 64 && ahead.len() != up.len() {
            return true; // added or removed at the end
        }
        // it's about to run out and we have more
        ahead.len() < 3 && up.len() > ahead.len()
    }

    pub fn on_track(&mut self, uri: &str) -> Change {
        if !self.managed {
            return Change::Foreign;
        }
        if let Some(i) = self.sent.iter().skip(self.sent_pos + 1).position(|u| u == uri) {
            self.sent_pos += 1 + i;
        } else if let Some(i) = self.sent.iter().take(self.sent_pos).rposition(|u| u == uri) {
            self.sent_pos = i;
        }
        if self.queue.first().is_some_and(|t| t.uri == uri) {
            self.queue.remove(0);
            self.in_queue = true;
            return Change::Followed;
        }
        if self.seq.get(self.pos + 1).is_some_and(|t| t.uri == uri) {
            self.pos += 1;
            self.in_queue = false;
            return Change::Followed;
        }
        if self.seq.get(self.pos).is_some_and(|t| t.uri == uri) {
            self.in_queue = false;
            return Change::Back;
        }
        if self.pos > 0 && self.seq[self.pos - 1].uri == uri {
            self.pos -= 1;
            self.in_queue = false;
            return Change::Back;
        }
        if let Some(j) = self.seq.iter().position(|t| t.uri == uri) {
            let back = j < self.pos;
            self.pos = j;
            self.in_queue = false;
            return if back { Change::Back } else { Change::Followed };
        }
        Change::Foreign
    }
}
