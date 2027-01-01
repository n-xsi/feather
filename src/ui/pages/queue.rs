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
            return empty(ui, "Nothing is playing", "Play something to see what's next.");
        };
        let next = self.ahead();
        section_head(ui, "Now playing", None);
        self.queue_line(ui, &now, Slot::Now);
        ui.add_space(30.0);

        let can_clear = !next.queue.is_empty() && !self.pb.locked;
        if section_head(ui, "Your queue", can_clear.then_some("Clear queue")) {
            self.clear_queue();
        }
        if next.queue.is_empty() {
            quiet(ui, "Songs in your queue play first. Right-click a song to add it.");
        }
        self.queued_rows(ui, &next.queue, "queue-page", Self::queue_line);
        ui.add_space(30.0);

        if next.looking || !next.rest.is_empty() {
            section_head(ui, &next.heading, None);
        }
        for (i, t) in next.rest.iter().enumerate() {
            self.queue_line(ui, t, Slot::Next(i));
        }
        if next.looking {
            bone_rows(ui, 4);
        }
        let more = self.pb.rest_total.saturating_sub(next.rest.len());
        if more > 0 {
            ui.add_space(10.0);
            let more = format!("And {} after these", plural(more, "song"));
            ui.label(egui::RichText::new(more).font(body(13.5)).color(tone().dim));
        }
    }

    fn queue_line(&mut self, ui: &mut Ui, t: &Track, slot: Slot) -> Response {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
        let id = Id::unique(("queue-line", format!("{slot:?}")));
        let sense = self.slot_sense(slot);
        let resp = ui.interact(rect, id, sense);
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let look = RowLook {
            lead: match slot {
                Slot::Now => String::new(),
                Slot::Queued(i) | Slot::Next(i) => (i + 1).to_string(),
            },
            art: true,
            side: album_of(t),
            liked: self.liked(t, ""),
            now: (slot == Slot::Now).then_some(self.pb.playing),
            grip: sense.senses_drag(),
            cross: self.slot_cross(slot),
            lit: pointed_at(ui, rect) || menu_open(ui, &resp) || resp.dragged(),
            ..Default::default()
        };
        let hits = self.song_row(ui, rect, id, t, look);
        if hits.play || resp.double_clicked() {
            self.play_slot(slot);
        }
        if hits.cross {
            self.drop_slot(slot);
        }
        row_menu(&resp, &hits.more, |ui| self.slot_menu(ui, t, slot, true));
        resp
    }
}
