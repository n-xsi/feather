//! Changing the queue, and what's left of the list.

use super::Lineup;
use crate::model::Track;

impl Lineup {
    pub fn add(&mut self, t: Track) {
        self.queue.push(t);
    }

    pub fn play_next(&mut self, t: Track) {
        self.queue.insert(0, t);
    }

    pub fn remove(&mut self, i: usize) {
        if i < self.queue.len() {
            self.queue.remove(i);
        }
    }

    /// Remove the `j`-th track of `rest()` from this run of the list.
    pub fn remove_rest(&mut self, j: usize) {
        let k = self.pos + 1 + j;
        if k < self.seq.len() {
            self.seq.remove(k);
        }
    }

    /// Move queue item `from` so it ends up at position `to` (both of the queue as it is now).
    pub fn move_to(&mut self, from: usize, to: usize) {
        if from < self.queue.len() && from != to {
            let t = self.queue.remove(from);
            self.queue.insert(to.min(self.queue.len()), t);
        }
    }

    /// Move the `j`-th track of `rest()` into the queue, to play next.
    pub fn rest_to_queue(&mut self, j: usize) {
        let k = self.pos + 1 + j;
        if k < self.seq.len() {
            let t = self.seq.remove(k);
            self.queue.insert(0, t);
        }
    }

    pub fn clear(&mut self) {
        self.queue.clear();
    }
}
