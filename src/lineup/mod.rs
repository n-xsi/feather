//! Feather's own queue. Spotify's can't be edited through the API and survives new plays, so it
//! isn't used. Spotify gets a plain list of URIs: current song, queue, rest of the list. If ours
//! changes, the new list is sent when the song ends, so it doesn't interrupt anything.

mod edit;
mod shuffle;
mod sync;
#[cfg(test)]
mod tests;

pub use shuffle::shuffle_in_place;
pub use sync::Change;

use crate::model::Track;
use std::{collections::HashSet, iter::once};

#[derive(Default)]
pub struct Lineup {
    /// "playlist:ID", "liked", ...
    pub key: String,
    /// For turning shuffle off
    orig: Vec<Track>,
    /// Play order
    seq: Vec<Track>,
    /// The last one played from `seq`
    pos: usize,
    pub queue: Vec<Track>,
    /// The current song is from `queue`, `seq[pos]` is the one before it.
    in_queue: bool,
    /// Started from a single song
    pub radio: bool,
    /// False while another Spotify app decides what plays
    pub managed: bool,
    /// What Spotify has, and where it is in that
    sent: Vec<String>,
    sent_pos: usize,
}

impl Lineup {
    pub fn start(&mut self, key: &str, tracks: &[Track], target: &Track, shuffle: bool, radio: bool) {
        let playable: Vec<Track> = tracks.iter().filter(|t| t.playable()).cloned().collect();
        self.key = key.to_owned();
        self.radio = radio;
        self.managed = true;
        self.in_queue = false;
        if radio {
            self.orig = vec![target.clone()];
            self.seq = self.orig.clone();
            self.pos = 0;
            return;
        }
        self.orig = playable;
        if shuffle {
            let mut rest: Vec<Track> = self.orig.iter().filter(|t| t.uri != target.uri).cloned().collect();
            shuffle_in_place(&mut rest);
            self.seq = once(target.clone()).chain(rest).collect();
            self.pos = 0;
        } else {
            self.seq = self.orig.clone();
            self.pos = self.seq.iter().position(|t| t.uri == target.uri).unwrap_or(0);
        }
    }

    pub fn upcoming(&self) -> impl Iterator<Item = &Track> {
        self.queue.iter().chain(self.seq.iter().skip(self.pos + 1))
    }

    /// Without the queue
    pub fn rest(&self) -> &[Track] {
        self.seq.get(self.pos + 1..).unwrap_or(&[])
    }

    pub fn left(&self) -> usize {
        self.queue.len() + self.seq.len().saturating_sub(self.pos + 1)
    }

    pub fn all_uris(&self) -> HashSet<String> {
        self.seq.iter().chain(&self.queue).map(|t| t.uri.clone()).collect()
    }

    pub fn advance(&mut self) -> Option<Track> {
        if !self.queue.is_empty() {
            self.in_queue = true;
            return Some(self.queue.remove(0));
        }
        if self.pos + 1 < self.seq.len() {
            self.pos += 1;
            self.in_queue = false;
            return self.seq.get(self.pos).cloned();
        }
        None
    }

    pub fn back(&mut self) -> Option<Track> {
        if self.in_queue {
            self.in_queue = false;
            return self.seq.get(self.pos).cloned();
        }
        if self.pos > 0 {
            self.pos -= 1;
            return self.seq.get(self.pos).cloned();
        }
        None
    }

    /// The ones before it stay queued.
    pub fn jump_queue(&mut self, i: usize) -> Option<Track> {
        if i >= self.queue.len() {
            return None;
        }
        self.in_queue = true;
        Some(self.queue.remove(i))
    }

    /// Skips the ones before it.
    pub fn jump_rest(&mut self, j: usize) -> Option<Track> {
        let k = self.pos + 1 + j;
        if k >= self.seq.len() {
            return None;
        }
        self.pos = k;
        self.in_queue = false;
        self.seq.get(k).cloned()
    }

    pub fn extend(&mut self, tracks: Vec<Track>) {
        for t in tracks {
            if t.playable() && !self.seq.iter().any(|s| s.uri == t.uri) {
                self.orig.push(t.clone());
                self.seq.push(t);
            }
        }
    }

    pub fn set_shuffle(&mut self, on: bool) {
        if self.radio || self.seq.is_empty() {
            return;
        }
        let cur = self.seq[self.pos].clone();
        if on {
            let mut rest: Vec<Track> = self.orig.iter().filter(|t| t.uri != cur.uri).cloned().collect();
            shuffle_in_place(&mut rest);
            self.seq = once(cur).chain(rest).collect();
            self.pos = 0;
        } else {
            self.seq = self.orig.clone();
            self.pos = self.seq.iter().position(|t| t.uri == cur.uri).unwrap_or(0);
        }
    }

    /// Another Spotify app took over.
    pub fn release(&mut self) {
        self.managed = false;
        self.sent.clear();
        self.sent_pos = 0;
    }
}
