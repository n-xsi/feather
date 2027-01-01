//! Feather's own queue. Spotify's can't be edited through the API and survives new plays, so it
//! isn't used. Spotify gets a plain list of URIs: current song, queue, rest of the list. If ours
//! changes, its next song goes into Spotify's queue before the current one ends, so it doesn't
//! interrupt anything.

mod edit;
mod shuffle;
mod similar;
mod sync;
#[cfg(test)]
mod tests;

pub use shuffle::shuffle_in_place;
pub use similar::Seed;

use crate::model::Track;
use std::iter::once;

#[derive(Default)]
pub struct Lineup {
    /// "playlist:ID", "liked", ...
    key: String,
    /// The list in its own order, for turning shuffle off
    orig: Vec<Track>,
    /// Play order: the list, then similar songs
    seq: Vec<Track>,
    /// How many in `seq` are from the list
    listed: usize,
    /// The last one played from `seq`
    pos: usize,
    pub queue: Vec<Track>,
    /// The current song is from `queue`, `seq[pos]` is the one before it.
    in_queue: bool,
    /// Started from a single song, so the list is only that one
    single: bool,
    /// The list starts over at its end
    repeat: bool,
    /// False while another Spotify app decides what plays
    pub managed: bool,
    /// What Spotify has, and where it is in that
    sent: Vec<String>,
    sent_pos: usize,
    /// From Spotify's autoplay, not in `seq` yet
    suggested: Vec<Track>,
    /// Similar songs that were taken out, so they don't come back
    taken_out: Vec<Track>,
}

impl Lineup {
    /// The queue stays.
    pub fn start(&mut self, key: &str, tracks: &[Track], target: &Track, shuffle: bool, single: bool) {
        self.reset(key);
        self.single = single;
        self.orig =
            if single { vec![target.clone()] } else { tracks.iter().filter(|t| t.playable()).cloned().collect() };
        self.arrange(target, shuffle);
    }

    /// Goes on with what another app started. `rest` are similar songs if `similar`.
    pub fn take_over(&mut self, key: &str, now: Track, queue: &[Track], rest: &[Track], similar: bool) {
        self.reset(key);
        self.single = false;
        // theirs goes first, and ours can still be in it
        self.queue.retain(|t| !queue.iter().any(|q| q.uri == t.uri));
        self.queue.splice(0..0, queue.iter().cloned());
        self.seq = once(now).chain(rest.iter().cloned()).collect();
        self.listed = if similar { 1 } else { self.seq.len() };
        self.orig = self.seq[..self.listed].to_vec();
        self.pos = 0;
    }

    fn reset(&mut self, key: &str) {
        self.key = key.to_owned();
        self.managed = true;
        self.in_queue = false;
        self.suggested.clear();
        self.taken_out.clear();
    }

    /// Puts the list in play order. `cur` is the current song.
    fn arrange(&mut self, cur: &Track, shuffle: bool) {
        if shuffle {
            let mut rest: Vec<Track> = self.orig.iter().filter(|t| t.uri != cur.uri).cloned().collect();
            shuffle_in_place(&mut rest);
            self.seq = once(cur.clone()).chain(rest).collect();
            self.pos = 0;
        } else {
            self.seq = self.orig.clone();
            self.pos = self.seq.iter().position(|t| t.uri == cur.uri).unwrap_or(0);
        }
        self.listed = self.seq.len();
    }

    /// The song it started from, if it was only one
    pub fn started_from(&self) -> Option<&Track> {
        self.orig.first().filter(|_| self.single)
    }

    /// What's after the queue: the rest of the list, or similar songs once that's over.
    pub fn rest(&self) -> impl Iterator<Item = &Track> {
        let end = if self.on_similar() { self.seq.len() } else { self.listed };
        self.seq[..end].iter().skip(self.pos + 1).chain(&self.seq[..self.again()])
    }

    /// How many come again after the end of a repeated list, up to the current one
    fn again(&self) -> usize {
        if self.repeat && self.seq.len() == self.listed { self.pos } else { 0 }
    }

    /// Where the `j`th song of `rest` is in `seq`
    fn rest_at(&self, j: usize) -> Option<usize> {
        let k = self.pos + 1 + j;
        match k.checked_sub(self.seq.len()) {
            None => Some(k),
            Some(over) => (over < self.again()).then_some(over),
        }
    }

    /// Where `seq` goes on
    fn after(&self) -> Option<usize> {
        if self.pos + 1 < self.seq.len() {
            return Some(self.pos + 1);
        }
        (self.repeat && !self.seq.is_empty()).then_some(0)
    }

    pub fn next_song(&self) -> Option<&Track> {
        self.queue.first().or_else(|| self.seq.get(self.after()?))
    }

    /// Is the next song the same as the current one, but from another place?
    pub fn same_again(&self, current: &str) -> bool {
        let listed = || self.after().filter(|k| *k != self.pos).map(|k| &self.seq[k]);
        self.queue.first().or_else(listed).is_some_and(|t| t.uri == current)
    }

    pub fn advance(&mut self) -> Option<Track> {
        if !self.queue.is_empty() {
            self.in_queue = true;
            return Some(self.queue.remove(0));
        }
        self.go_to(self.after()?)
    }

    pub fn back(&mut self) -> Option<Track> {
        if self.in_queue {
            return self.go_to(self.pos);
        }
        self.go_to(self.pos.checked_sub(1)?)
    }

    fn go_to(&mut self, k: usize) -> Option<Track> {
        let t = self.seq.get(k)?.clone();
        self.pos = k;
        self.in_queue = false;
        Some(t)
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
        self.go_to(self.rest_at(j)?)
    }

    pub fn set_shuffle(&mut self, on: bool) {
        // too late once the list is over
        if self.pos >= self.listed {
            return;
        }
        let similar = self.seq.split_off(self.listed);
        let cur = self.seq[self.pos].clone();
        self.arrange(&cur, on);
        self.seq.extend(similar);
    }

    pub fn set_repeat(&mut self, on: bool) {
        self.repeat = on;
        // it starts over instead
        if on && !self.single && self.pos < self.listed {
            self.seq.truncate(self.listed);
        }
    }

    /// Another Spotify app took over.
    pub fn release(&mut self) {
        self.managed = false;
        self.sent.clear();
        self.sent_pos = 0;
    }
}
