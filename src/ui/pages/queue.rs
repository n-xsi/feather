//! The queue page: everything that plays next, to manage it.

use crate::ui::{
    prelude::*,
    queue::Slot,
    rows::{RowLook, album_of},
};

impl App {
    pub fn page_queue(&mut self, ui: &mut Ui) {
        ui.spacing_mut().item_spacing.y = 0.0;
        page_title(ui, "Queue");
        let Some(now) = self.pb.track.clone() else {
            return empty(ui, "Nothing is playing", "Play something, and what comes next shows up here.");
        };
        let next = self.ahead();
        section_head(ui, "Now playing", None);
        self.queue_line(ui, &now, Slot::Now);
        ui.add_space(30.0);

        if section_head(ui, "In your queue", (!next.queue.is_empty()).then_some("Clear queue")) {
            self.clear_queue();
        }
        if next.queue.is_empty() {
            quiet(ui, "Songs you queue play before the rest of the list. Right-click any song to add it.");
        }
        self.queued_rows(ui, &next.queue, "queue-page", Self::queue_line);
        ui.add_space(30.0);

        if !next.list.is_empty() {
            section_head(ui, &next.heading, None);
            for (i, t) in next.list.iter().enumerate() {
                self.queue_line(ui, t, Slot::Next(i));
            }
            let rest = self.pb.rest_total.saturating_sub(next.list.len());
            if rest > 0 {
                ui.add_space(10.0);
                let more = format!("And {} after these", plural(rest, "song"));
                ui.label(egui::RichText::new(more).font(body(13.5)).color(tone().dim));
            }
            ui.add_space(30.0);
        }
        if !next.similar.is_empty() {
            section_head(ui, "Similar songs", None);
            for (i, t) in next.similar.iter().enumerate() {
                self.queue_line(ui, t, Slot::Similar(i));
            }
        }
    }

    fn queue_line(&mut self, ui: &mut Ui, t: &Track, slot: Slot) -> Response {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
        let queued = matches!(slot, Slot::Queued(_));
        let id = Id::unique(("queue-line", format!("{slot:?}")));
        let resp = ui.interact(rect, id, if queued { Sense::click_and_drag() } else { Sense::click() });
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let look = RowLook {
            lead: match slot {
                Slot::Now => String::new(),
                Slot::Queued(i) | Slot::Next(i) | Slot::Similar(i) => (i + 1).to_string(),
            },
            art: true,
            side: album_of(t),
            liked: self.liked(t, ""),
            now: (slot == Slot::Now).then_some(self.pb.playing),
            grip: queued,
            cross: slot.cross(),
            lit: pointed_at(ui, rect) || menu_open(ui, &resp) || resp.dragged(),
            ..Default::default()
        };
        let hits = self.song_row(ui, rect, id, t, look);
        if hits.play || resp.double_clicked() {
            self.play_slot(slot, t);
        }
        if hits.cross {
            self.drop_slot(slot);
        }
        row_menu(&resp, &hits.more, |ui| self.slot_menu(ui, t, slot, true));
        resp
    }
}
