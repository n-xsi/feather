//! For the column and full screen.

use crate::ui::{jump::JUMP_H, prelude::*, queue::Slot};

impl App {
    /// `k` is the scale, 1 in the column.
    pub fn after_now(&mut self, ui: &mut Ui, k: f32) {
        let next = self.ahead();
        if next.queue.is_empty() && next.rest.is_empty() && !next.looking {
            group(ui, "Nothing after this. Songs you add to the queue show up here.", None, k);
            return;
        }
        if !next.queue.is_empty() {
            if group(ui, "Your queue", (!self.pb.locked).then_some("Clear"), k) {
                self.clear_queue();
            }
            self.queued_rows(ui, &next.queue, "up-next", |app, ui, t, slot| app.next_row(ui, t, slot, k));
        }
        if next.looking || !next.rest.is_empty() {
            group(ui, &next.heading, None, k);
        }
        for (i, t) in next.rest.iter().enumerate() {
            self.next_row(ui, t, Slot::Next(i), k);
        }
        if next.looking {
            bone_lines(ui, k);
        }
        ui.add_space(10.0);
    }

    fn next_row(&mut self, ui: &mut Ui, t: &Track, slot: Slot, k: f32) -> Response {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), row_h(k)), Sense::hover());
        let id = Id::unique(("up-next", format!("{slot:?}")));
        let resp = ui.interact(rect, id, self.slot_sense(slot));
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let lit = pointed_at(ui, rect) || resp.context_menu_opened();
        hover_fill(ui, rect, id, lit, R_CARD, tone().card);

        // room for the buttons on hover
        let cross = self.slot_cross(slot).filter(|_| lit);
        let up = match slot {
            Slot::Queued(i @ 1..) if cross.is_some() => Some(i),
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
            self.play_slot(slot);
        }
        resp.context_menu(|ui| self.slot_menu(ui, t, slot, false));
        resp
    }
}

pub fn row_h(k: f32) -> f32 {
    (JUMP_H * k).round()
}

/// Returns whether `act` was clicked.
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

fn cover_in(r: Rect, k: f32) -> Rect {
    let size = (38.0 * k).round();
    Rect::from_min_size(pos2(r.left() + 8.0, r.center().y - size / 2.0), Vec2::splat(size))
}

/// Where similar songs will be
fn bone_lines(ui: &mut Ui, k: f32) {
    for share in [0.52, 0.38, 0.6, 0.44] {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), row_h(k)), Sense::hover());
        let a = cover_in(r, k);
        bone(ui, a, R_ART);
        let (x, w) = (a.right() + 11.0 * k, r.width() * share);
        bone(ui, Rect::from_min_size(pos2(x, r.center().y - 13.0 * k), vec2(w, 10.0 * k)), 5);
        bone(ui, Rect::from_min_size(pos2(x, r.center().y + 5.0 * k), vec2(w * 0.6, 8.0 * k)), 4);
    }
}

/// Leaves `end` free on the right.
pub fn song_line(ui: &Ui, r: Rect, t: &Track, now: bool, end: f32, k: f32) {
    let a = cover_in(r, k);
    art(ui, a, t.image((a.width() * ui.ctx().pixels_per_point()) as u32).as_deref(), R_ART, ic::NOTE);
    let x = a.right() + 11.0 * k;
    let w = r.right() - 10.0 - end - x;
    text_pair_in(ui, pos2(x, r.center().y), w, [13.5 * k, 12.0 * k], &t.name, &t.artist_line(), now);
}
