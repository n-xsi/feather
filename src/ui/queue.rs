use crate::ui::{prelude::*, reorder::reorder};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Slot {
    Now,
    /// In the queue
    Queued(usize),
    /// Later in the list that's playing
    Next(usize),
    /// One of the similar songs after that
    Similar(usize),
}

impl Slot {
    /// Tooltip of the cross on its row
    pub fn cross(self) -> Option<&'static str> {
        match self {
            Slot::Queued(_) => Some("Remove from queue"),
            Slot::Next(_) => Some("Skip this one"),
            Slot::Now | Slot::Similar(_) => None,
        }
    }
}

pub struct Ahead {
    pub queue: Vec<Track>,
    /// From the list that's playing
    pub list: Vec<Track>,
    pub heading: String,
    pub similar: Vec<Track>,
}

impl App {
    /// A copy, since drawing it can change it
    pub fn ahead(&self) -> Ahead {
        let from = self.pb.context.as_deref().map(|k| self.context_title(k)).unwrap_or_default();
        let similar = self.pb.radio || self.pb.upcoming.is_empty();
        Ahead {
            queue: self.pb.queue.clone(),
            list: self.pb.upcoming.clone(),
            heading: if from.is_empty() { "After that".into() } else { format!("From {from}") },
            similar: if similar { self.pb.autoplay.clone() } else { Vec::new() },
        }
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

    pub fn play_slot(&mut self, slot: Slot, t: &Track) {
        self.acts.push(match slot {
            Slot::Now => Act::Cmd(Cmd::TogglePause),
            Slot::Queued(i) => Act::Cmd(Cmd::JumpQueue(i)),
            Slot::Next(i) => Act::Cmd(Cmd::JumpNext(i)),
            // a single song, so radio follows
            Slot::Similar(_) => Act::play("radio", std::slice::from_ref(t), 0),
        });
    }

    /// The queue page has a few more entries than the column.
    pub fn slot_menu(&mut self, ui: &mut Ui, t: &Track, slot: Slot, page: bool) {
        if slot != Slot::Now && menu_pick(ui, ic::PLAY, "Play now") {
            self.play_slot(slot, t);
        }
        match slot {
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
                let (label, cmd) = if page {
                    ("Move to your queue", Cmd::NextToQueue(i))
                } else {
                    ("Play next", Cmd::PlayNext(t.clone()))
                };
                if menu_pick(ui, ic::QUEUE, label) {
                    self.cmd(cmd);
                }
            }
            Slot::Similar(_) => {
                if menu_pick(ui, ic::ADD, "Add to queue") {
                    self.cmd(Cmd::Enqueue(t.clone()));
                }
            }
        }
        if let Some(label) = slot.cross()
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
