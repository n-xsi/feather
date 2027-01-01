use crate::ui::{prelude::*, reorder::reorder};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    Now,
    /// In the queue
    Queued(usize),
    /// After the queue
    Next(usize),
}

pub struct Ahead {
    pub queue: Vec<Track>,
    /// After the queue: the rest of the list, or similar songs
    pub rest: Vec<Track>,
    pub heading: String,
    /// Similar songs aren't here yet.
    pub looking: bool,
}

impl App {
    /// A copy, since drawing it can change it
    pub fn ahead(&self) -> Ahead {
        Ahead {
            queue: self.pb.queue.clone(),
            rest: self.pb.upcoming.clone(),
            heading: self.rest_heading(),
            looking: self.pb.similar && self.pb.upcoming.is_empty(),
        }
    }

    /// Says where the songs after the queue come from.
    fn rest_heading(&self) -> String {
        let key = self.pb.context.as_deref().unwrap_or_default();
        let title = self.pb.started_from.clone().unwrap_or_else(|| self.context_title(key));
        let from = match key.split(':').next() {
            _ if !title.is_empty() => &title,
            Some("playlist") => "this playlist",
            Some("album") => "this album",
            Some("artist") => "this artist",
            _ => return if self.pb.similar { "Similar songs".into() } else { "Next songs".into() },
        };
        if self.pb.similar { format!("Similar to {from}") } else { format!("Next from {from}") }
    }

    /// Can be reordered by dragging.
    pub fn queued_rows(
        &mut self,
        ui: &mut Ui,
        songs: &[Track],
        salt: &str,
        row: impl Fn(&mut Self, &mut Ui, &Track, Slot) -> Response,
    ) {
        let mut rows = Vec::with_capacity(songs.len());
        let mut dragged = None;
        for (i, t) in songs.iter().enumerate() {
            let r = row(self, ui, t, Slot::Queued(i));
            if r.drag_started() {
                dragged = Some(i);
            }
            rows.push(r.rect);
        }
        if let Some((from, to)) = reorder(ui, &rows, dragged, salt) {
            self.move_queued(from, to);
        }
    }

    pub fn slot_sense(&self, slot: Slot) -> Sense {
        if matches!(slot, Slot::Queued(_)) && !self.pb.locked { Sense::click_and_drag() } else { Sense::click() }
    }

    /// Tooltip of the cross on its row
    pub fn slot_cross(&self, slot: Slot) -> Option<&'static str> {
        match slot {
            _ if self.pb.locked => None,
            Slot::Now => None,
            Slot::Queued(_) => Some("Remove from queue"),
            Slot::Next(_) => Some("Skip this one"),
        }
    }

    pub fn play_slot(&mut self, slot: Slot) {
        self.cmd(match slot {
            Slot::Now => Cmd::TogglePause,
            Slot::Queued(i) => Cmd::JumpQueue(i),
            Slot::Next(i) => Cmd::JumpNext(i),
        });
    }

    /// The queue page has a few more entries than the column.
    pub fn slot_menu(&mut self, ui: &mut Ui, t: &Track, slot: Slot, page: bool) {
        if slot != Slot::Now && menu_pick(ui, ic::PLAY, "Play now") {
            self.play_slot(slot);
        }
        match slot {
            _ if self.pb.locked => {}
            Slot::Now => {}
            Slot::Queued(i) => {
                let last = self.pb.queue.len().saturating_sub(1);
                let moves = [
                    (i > 0, ic::UP, "Move to top", 0),
                    (i > 0, ic::UP, "Move up", i.saturating_sub(1)),
                    (i < last, ic::DOWN, "Move down", i + 1),
                    (i < last && page, ic::DOWN, "Move to bottom", last),
                ];
                for (possible, glyph, label, to) in moves {
                    if possible && menu_pick(ui, glyph, label) {
                        self.move_queued(i, to);
                    }
                }
            }
            Slot::Next(i) => {
                if menu_pick(ui, ic::QUEUE, "Play next") {
                    self.cmd(Cmd::NextToQueue(i));
                }
            }
        }
        if let Some(label) = self.slot_cross(slot)
            && menu_pick(ui, ic::CLOSE, label)
        {
            self.drop_slot(slot);
        }
        self.go_items(ui, t);
        if page {
            self.like_item(ui, t, "");
        }
    }

    // changes show right away, the backend confirms them a moment later

    pub fn drop_slot(&mut self, slot: Slot) {
        match slot {
            Slot::Queued(i) if i < self.pb.queue.len() => {
                self.pb.queue.remove(i);
                self.cmd(Cmd::Dequeue(i));
            }
            Slot::Next(i) => self.cmd(Cmd::RemoveNext(i)),
            _ => {}
        }
    }

    pub fn move_queued(&mut self, from: usize, to: usize) {
        if from < self.pb.queue.len() && from != to {
            let t = self.pb.queue.remove(from);
            self.pb.queue.insert(to.min(self.pb.queue.len()), t);
        }
        self.cmd(Cmd::QueueMove(from, to));
    }

    pub fn clear_queue(&mut self) {
        self.pb.queue.clear();
        self.cmd(Cmd::ClearQueue);
    }
}
