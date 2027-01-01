//! The column on the right: what's next, and places to go back to.

use crate::ui::{
    prelude::*,
    up_next::{row_h, song_line},
};

impl App {
    pub fn has_column(&self) -> bool {
        // the queue page has all of it already
        self.show_queue && self.fit != Fit::Slim && self.nav.route != Route::Queue
    }

    pub fn column(&mut self, ui: &mut Ui, rect: Rect) {
        let inner = Rect::from_min_max(rect.min + vec2(18.0, GAP), rect.max - vec2(14.0, 0.0));
        self.column_head(ui, inner);
        let jump_h = self.column_jumps(ui, inner);
        let list = Rect::from_min_max(
            pos2(inner.left() - 8.0, inner.top() + TOP_H + 2.0),
            pos2(inner.right(), inner.bottom() - jump_h),
        );
        self.up_next(ui, list);
    }

    /// Opens the queue page.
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

    fn up_next(&mut self, ui: &mut Ui, rows: Rect) {
        // room for the scroll bar
        let rect = rows.with_max_x(rows.right() + 8.0);
        ui.scope_builder(egui::UiBuilder::new().max_rect(rect).id_salt("up-next"), |ui| {
            ui.set_clip_rect(rect.intersect(ui.clip_rect()));
            ui.spacing_mut().item_spacing.y = 0.0;
            let area = egui::ScrollArea::vertical().id_salt("queue").auto_shrink([false, false]);
            let out = area.show(ui, |ui| {
                ui.set_max_width(rows.width());
                if let Some(t) = self.pb.track.clone() {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), row_h(1.0)), Sense::hover());
                    ui.painter().rect_filled(r, R_CARD, tone().raised);
                    song_line(ui, r, &t, true, 30.0, 1.0);
                    playing_bars(ui, pos2(r.right() - 22.0, r.center().y), self.pb.playing);
                    ui.add_space(6.0);
                }
                self.after_now(ui, 1.0);
            });
            soft_edges(ui, &out);
        });
    }
}
