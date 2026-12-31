//! The right column: what plays next, and places to go back to.

use crate::ui::{jump::JUMP_H, prelude::*, queue::Slot};

/// Height of a song in the column.
const H: f32 = JUMP_H;

impl App {
    /// Whether the column shows: there's room for it, and it isn't switched off.
    pub fn has_column(&self) -> bool {
        // (The queue's own page says all of it.)
        self.show_queue && self.fit != Fit::Slim && self.nav.route != Route::Queue
    }

    pub fn column(&mut self, ui: &mut Ui, rect: Rect) {
        let inner = Rect::from_min_max(rect.min + vec2(18.0, GAP), rect.max - vec2(14.0, 0.0));
        self.column_head(ui, inner);
        let jump_h = self.column_jumps(ui, inner);
        let list = Rect::from_min_max(
            pos2(inner.left() - 8.0, inner.top() + TOP_H - 6.0),
            pos2(inner.right(), inner.bottom() - jump_h),
        );
        self.up_next(ui, list);
    }

    /// The column's heading, beside the window's buttons. It leads to the whole queue.
    fn column_head(&mut self, ui: &mut Ui, inner: Rect) {
        let g = ui.painter().layout_no_wrap("Up next".into(), heavy(18.0), TEXT);
        let cy = inner.top() + TOP_H / 2.0;
        let r = Rect::from_min_size(pos2(inner.left(), cy - g.size().y / 2.0), g.size());
        let resp = ui.interact(r.expand(6.0), Id::unique("up-next-head"), Sense::click());
        ui.painter().galley(r.min, g, TEXT);
        let t = hover_t(ui, resp.id, resp.hovered());
        if t > 0.0 {
            ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, TEXT.gamma_multiply(t)));
        }
        describe(&resp, "Open the queue");
        if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Open the queue").clicked() {
            self.open(Route::Queue);
        }
    }

    /// The song on now, then everything after it.
    fn up_next(&mut self, ui: &mut Ui, rect: Rect) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect).id_salt("up-next"), |ui| {
            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
            ui.spacing_mut().item_spacing.y = 0.0;
            let area = egui::ScrollArea::vertical().id_salt("queue").auto_shrink([false, false]);
            let out = area.show(ui, |ui| {
                if let Some(t) = self.pb.track.clone() {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), H), Sense::hover());
                    ui.painter().rect_filled(r, R_CARD, tone().raised);
                    song_line(ui, r, &t, true, 30.0);
                    playing_bars(ui, pos2(r.right() - 22.0, r.center().y), self.pb.playing);
                    ui.add_space(6.0);
                }
                self.after_now(ui);
            });
            soft_edges(ui, &out);
        });
    }

    fn after_now(&mut self, ui: &mut Ui) {
        let next = self.ahead();
        if next.queue.is_empty() && next.list.is_empty() && next.similar.is_empty() {
            group(ui, "Nothing after this. Songs you add to the queue show up here.", None);
            return;
        }
        if !next.queue.is_empty() {
            if group(ui, "In your queue", Some("Clear")) {
                self.clear_queue();
            }
            self.queued_rows(ui, &next.queue, "up-next", Self::next_row);
        }
        if !next.list.is_empty() {
            group(ui, &next.heading, None);
            for (i, t) in next.list.iter().enumerate() {
                self.next_row(ui, t, Slot::Next(i));
            }
        }
        if !next.similar.is_empty() {
            group(ui, "Similar songs", None);
            for (i, t) in next.similar.iter().enumerate() {
                self.next_row(ui, t, Slot::Similar(i));
            }
        }
        ui.add_space(10.0);
    }

    fn next_row(&mut self, ui: &mut Ui, t: &Track, slot: Slot) -> Response {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), H), Sense::hover());
        let id = Id::unique(("up-next", format!("{slot:?}")));
        let queued = matches!(slot, Slot::Queued(_));
        let resp = ui.interact(rect, id, if queued { Sense::click_and_drag() } else { Sense::click() });
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let lit = pointed_at(ui, rect) || resp.context_menu_opened();
        hover_fill(ui, rect, id, lit, R_CARD, tone().page);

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
        song_line(ui, rect, t, false, taken);
        let at = |n: f32| pos2(rect.right() - 22.0 - n * 28.0, rect.center().y);
        if let Some(tip) = cross
            && icon_btn(ui, at(0.0), 28.0, (ic::CLOSE, 9.5), false, tip, id.with("x")).clicked()
        {
            self.drop_slot(slot);
        }
        if let Some(i) = up
            && icon_btn(ui, at(1.0), 28.0, (ic::UP, 10.0), false, "Move to top", id.with("up")).clicked()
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

/// A quiet label over some rows, with an action at its end. Returns whether that was clicked.
fn group(ui: &mut Ui, label: &str, act: Option<&str>) -> bool {
    let w = ui.available_width();
    let g = wrap_galley(ui, label, semi(12.5), tone().dim, w - 16.0 - if act.is_some() { 50.0 } else { 0.0 }, 3);
    let (r, _) = ui.allocate_exact_size(vec2(w, g.size().y + 16.0), Sense::hover());
    ui.painter().galley(pos2(r.left() + 8.0, r.bottom() - 6.0 - g.size().y), g, TEXT);
    let Some(act) = act else { return false };
    let r = Rect::from_min_max(pos2(r.right() - 54.0, r.top() + 4.0), r.max);
    let resp = ui.interact(r, Id::unique(("group", label)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let col = lerp_color(tone().dim, TEXT, hover_t(ui, resp.id, resp.hovered()));
    ui.painter().text(r.right_center() - vec2(10.0, 0.0), Align2::RIGHT_CENTER, act, semi(12.5), col);
    describe(&resp, act);
    resp.clicked()
}

/// A song's cover, title and artists; `end` is left free at the right.
fn song_line(ui: &Ui, r: Rect, t: &Track, now: bool, end: f32) {
    let a = Rect::from_min_size(pos2(r.left() + 8.0, r.center().y - 19.0), vec2(38.0, 38.0));
    art(ui, a, t.image(64).as_deref(), R_ART, ic::NOTE);
    let x = a.right() + 11.0;
    text_pair(ui, pos2(x, r.center().y), r.right() - 10.0 - end - x, &t.name, &t.artist_line(), now);
}
