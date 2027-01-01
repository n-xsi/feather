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

    /// Both are positions in the queue as it is now.
    pub fn move_to(&mut self, from: usize, to: usize) {
        if from < self.queue.len() && from != to {
            let t = self.queue.remove(from);
            self.queue.insert(to.min(self.queue.len()), t);
        }
    }

    pub fn clear(&mut self) {
        self.queue.clear();
    }

    pub fn remove_rest(&mut self, j: usize) {
        self.take_rest(j);
    }

    /// To the front of the queue
    pub fn rest_to_queue(&mut self, j: usize) {
        if let Some(t) = self.take_rest(j) {
            self.play_next(t);
        }
    }

    fn take_rest(&mut self, j: usize) -> Option<Track> {
        let k = self.rest_at(j)?;
        let t = self.seq.remove(k);
        if k < self.listed {
            self.listed -= 1;
            // or shuffle would bring it back
            if let Some(i) = self.orig.iter().position(|o| o.uri == t.uri) {
                self.orig.remove(i);
            }
        } else {
            self.taken_out.push(t.clone());
        }
        if k < self.pos {
            self.pos -= 1;
        }
        Some(t)
    }
}
