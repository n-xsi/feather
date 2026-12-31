//! The songs that come next, as the column and the full-screen player list them.

use crate::ui::{jump::JUMP_H, prelude::*, queue::Slot};

impl App {
    /// Everything after the song on now. `k` is how large it's drawn: 1 in the column.
    pub fn after_now(&mut self, ui: &mut Ui, k: f32) {
        let next = self.ahead();
        if next.queue.is_empty() && next.list.is_empty() && next.similar.is_empty() {
            group(ui, "Nothing after this. Songs you add to the queue show up here.", None, k);
            return;
        }
        if !next.queue.is_empty() {
            if group(ui, "In your queue", Some("Clear"), k) {
                self.clear_queue();
            }
            self.queued_rows(ui, &next.queue, "up-next", |app, ui, t, slot| app.next_row(ui, t, slot, k));
        }
        if !next.list.is_empty() {
            group(ui, &next.heading, None, k);
            for (i, t) in next.list.iter().enumerate() {
                self.next_row(ui, t, Slot::Next(i), k);
            }
        }
        if !next.similar.is_empty() {
            group(ui, "Similar songs", None, k);
            for (i, t) in next.similar.iter().enumerate() {
                self.next_row(ui, t, Slot::Similar(i), k);
            }
        }
        ui.add_space(10.0);
    }

    fn next_row(&mut self, ui: &mut Ui, t: &Track, slot: Slot, k: f32) -> Response {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), row_h(k)), Sense::hover());
        let id = Id::unique(("up-next", format!("{slot:?}")));
        let queued = matches!(slot, Slot::Queued(_));
        let resp = ui.interact(rect, id, if queued { Sense::click_and_drag() } else { Sense::click() });
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let lit = pointed_at(ui, rect) || resp.context_menu_opened();
        hover_fill(ui, rect, id, lit, R_CARD, tone().card);

        // Buttons take the end of the row under the pointer.
        let cross = slot.cross().filter(|_| lit);
        let up = match slot {
            Slot::Queued(i @ 1..) if lit => Some(i),
            _ => None,
        };
        let taken = match (up, cross) {
            (Some(_), _) => 58.0,
            (None, Some(_)) => 32.0,
            (None, None) => 0.0,
        };
        song_line(ui, rect, t, false, taken * k, k);
        let at = |n: f32| pos2(rect.right() - (22.0 + n * 28.0) * k, rect.center().y);
        if let Some(tip) = cross
            && icon_btn(ui, at(0.0), 28.0 * k, (ic::CLOSE, 9.5 * k), false, tip, id.with("x")).clicked()
        {
            self.drop_slot(slot);
        }
        if let Some(i) = up
            && icon_btn(ui, at(1.0), 28.0 * k, (ic::UP, 10.0 * k), false, "Move to top", id.with("up")).clicked()
        {
            self.move_queued(i, 0);
        }
        if resp.double_clicked() {
            self.play_slot(slot, t);
        }
        resp.context_menu(|ui| self.slot_menu(ui, t, slot, false));
        resp
    }
}

/// How high a song's row is.
pub fn row_h(k: f32) -> f32 {
    (JUMP_H * k).round()
}

/// A quiet label over some rows, with an action at its end. Returns whether that was clicked.
fn group(ui: &mut Ui, label: &str, act: Option<&str>, k: f32) -> bool {
    let (w, font) = (ui.available_width(), semi(12.5 * k));
    let end = if act.is_some() { 50.0 * k } else { 0.0 };
    let g = wrap_galley(ui, label, font.clone(), tone().dim, w - 16.0 - end, 3);
    let (r, _) = ui.allocate_exact_size(vec2(w, g.size().y + 16.0 * k), Sense::hover());
    ui.painter().galley(pos2(r.left() + 8.0, r.bottom() - 6.0 * k - g.size().y), g, TEXT);
    let Some(act) = act else { return false };
    let r = Rect::from_min_max(pos2(r.right() - 54.0 * k, r.top() + 4.0), r.max);
    let resp = ui.interact(r, Id::unique(("group", label)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let col = lerp_color(tone().dim, TEXT, hover_t(ui, resp.id, resp.hovered()));
    ui.painter().text(r.right_center() - vec2(10.0, 0.0), Align2::RIGHT_CENTER, act, font, col);
    describe(&resp, act);
    resp.clicked()
}

/// A song's cover, title and artists; `end` is left free at the right.
pub fn song_line(ui: &Ui, r: Rect, t: &Track, now: bool, end: f32, k: f32) {
    let size = (38.0 * k).round();
    let a = Rect::from_min_size(pos2(r.left() + 8.0, r.center().y - size / 2.0), Vec2::splat(size));
    art(ui, a, t.image((size * ui.ctx().pixels_per_point()) as u32).as_deref(), R_ART, ic::NOTE);
    let x = a.right() + 11.0 * k;
    let w = r.right() - 10.0 - end - x;
    text_pair_in(ui, pos2(x, r.center().y), w, [13.5 * k, 12.0 * k], &t.name, &t.artist_line(), now);
}
