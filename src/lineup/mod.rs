//! What plays next, owned by Feather rather than Spotify.
//!
//! Spotify's own queue can't be edited (nothing can be removed, reordered or cleared through
//! the API) and it survives new plays, so Feather never uses it. Instead Feather keeps the play
//! order (`seq`, shuffled or not) and the user's queue here, and hands Spotify one plain list
//! of track URIs: the current track, then the queue, then the rest of `seq`. When the two drift
//! apart (the queue was edited, shuffle toggled), the backend re-sends the list at the end of
//! the current song, so edits never interrupt what's playing.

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
    /// Page the music was started from ("playlist:ID", "liked", ...).
    pub key: String,
    /// The list in its original order (for turning shuffle off).
    orig: Vec<Track>,
    /// Play order.
    seq: Vec<Track>,
    /// Index in `seq` of the latest track played from it.
    pos: usize,
    /// Tracks the user queued; they play before the rest of `seq`.
    pub queue: Vec<Track>,
    /// The current track came from `queue` (so `seq[pos]` is the one before it).
    in_queue: bool,
    /// Started from a single song (search, home): Spotify's autoplay radio follows it.
    pub radio: bool,
    /// False when playback was started somewhere else (another Spotify app).
    pub managed: bool,
    /// The URI list Spotify was last given, and where it is in it.
    sent: Vec<String>,
    sent_pos: usize,
}

impl Lineup {
    /// Start `tracks` at `target`. With `shuffle`, the rest is put in a fresh random order.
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

    /// Everything after the current track, in order.
    pub fn upcoming(&self) -> impl Iterator<Item = &Track> {
        self.queue.iter().chain(self.seq.iter().skip(self.pos + 1))
    }

    /// The context part of what's coming (after the queue).
    pub fn rest(&self) -> &[Track] {
        self.seq.get(self.pos + 1..).unwrap_or(&[])
    }

    /// How many songs are left after the current one (queue included).
    pub fn left(&self) -> usize {
        self.queue.len() + self.seq.len().saturating_sub(self.pos + 1)
    }

    /// Every URI the list has played or will play.
    pub fn all_uris(&self) -> HashSet<String> {
        self.seq.iter().chain(&self.queue).map(|t| t.uri.clone()).collect()
    }

    /// Move to the next track; returns it.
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

    /// Step back; returns the track to play.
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

    /// Play queue item `i` now (the items before it stay queued).
    pub fn jump_queue(&mut self, i: usize) -> Option<Track> {
        if i >= self.queue.len() {
            return None;
        }
        self.in_queue = true;
        Some(self.queue.remove(i))
    }

    /// Play the `j`-th track of `rest()` now, skipping the ones before it.
    pub fn jump_rest(&mut self, j: usize) -> Option<Track> {
        let k = self.pos + 1 + j;
        if k >= self.seq.len() {
            return None;
        }
        self.pos = k;
        self.in_queue = false;
        self.seq.get(k).cloned()
    }

    /// Radio: add songs to the end of the list (ones already in it are skipped).
    pub fn extend(&mut self, tracks: Vec<Track>) {
        for t in tracks {
            if t.playable() && !self.seq.iter().any(|s| s.uri == t.uri) {
                self.orig.push(t.clone());
                self.seq.push(t);
            }
        }
    }

    /// Reorder what's left of the list; the current track keeps playing.
    pub fn set_shuffle(&mut self, on: bool) {
        if self.radio || self.seq.is_empty() {
            return;
        }
        let cur = self.seq[self.pos].clone();
        if on {
            // Like Spotify: everything except the current song, in a fresh random order.
            let mut rest: Vec<Track> = self.orig.iter().filter(|t| t.uri != cur.uri).cloned().collect();
            shuffle_in_place(&mut rest);
            self.seq = once(cur).chain(rest).collect();
            self.pos = 0;
        } else {
            self.seq = self.orig.clone();
            self.pos = self.seq.iter().position(|t| t.uri == cur.uri).unwrap_or(0);
        }
    }

    /// Playback moved somewhere Feather didn't start (another Spotify app).
    pub fn release(&mut self) {
        self.managed = false;
        self.sent.clear();
        self.sent_pos = 0;
    }
}
