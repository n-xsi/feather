use crate::ui::prelude::*;

/// Title and one line
const TEXT_H: f32 = 50.0;

#[derive(Clone, Copy)]
pub struct CardRow {
    /// How many fit
    pub fit: usize,
    /// Width of a card and height of its cover
    pub w: f32,
    gap: f32,
}

impl CardRow {
    pub fn of(width: f32) -> Self {
        let gap = 20.0;
        // bigger covers on wide pages, not just more
        let least = egui::remap_clamp(width, 900.0..=1700.0, 152.0..=196.0);
        let fit = (((width + gap) / (least + gap)).floor() as usize).max(2);
        CardRow { fit, w: (width - gap * (fit as f32 - 1.0)) / fit as f32, gap }
    }

    pub fn card(&self, start: Pos2, i: usize) -> Rect {
        Rect::from_min_size(start + vec2(i as f32 * self.step(), 0.0), vec2(self.w, self.w + TEXT_H))
    }

    fn step(&self) -> f32 {
        self.w + self.gap
    }
}

impl App {
    /// As many as fit. After a `rail_head` it's all of them, scrolled sideways.
    pub fn shelf(&mut self, ui: &mut Ui, count: usize, mut card: impl FnMut(&mut Self, &mut Ui, Rect, usize)) {
        let row = CardRow::of(ui.available_width());
        let rect = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), row.w + TEXT_H));
        let visible = ui.is_rect_visible(rect);
        let Some((head, id)) = self.page.rail.take() else {
            for i in 0..count.min(if visible { row.fit } else { 0 }) {
                card(self, ui, row.card(rect.min, i), i);
            }
            ui.allocate_space(rect.size());
            return;
        };
        ui.allocate_space(rect.size());
        if !visible && !ui.is_rect_visible(head) {
            return;
        }
        let x = rail_scroll(ui, head, rect, id, count, row);
        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect));
        inner.set_clip_rect(rect.intersect(ui.clip_rect()));
        for i in 0..count {
            let at = row.card(rect.min, i).translate(vec2(-x, 0.0));
            if at.right() > rect.left() && at.left() < rect.right() {
                card(self, &mut inner, at, i);
            }
        }
    }

    /// Goes before `shelf` and has arrows to scroll it. A different `of` starts at the first card
    /// again.
    pub fn rail_head(&mut self, ui: &mut Ui, title: &str, of: &str) {
        let w = ui.available_width();
        let g = line_galley(ui, title, heavy(20.0), TEXT, w - 84.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
        ui.painter().galley(pos2(r.left(), r.center().y - g.size().y / 2.0), g, TEXT);
        ui.add_space(8.0);
        self.page.rail = Some((r, Id::unique(("rail", title, of))));
    }

    /// Like `shelf`, but wraps
    pub fn card_grid(&mut self, ui: &mut Ui, count: usize, mut card: impl FnMut(&mut Self, &mut Ui, Rect, usize)) {
        let row = CardRow::of(ui.available_width());
        for first in (0..count).step_by(row.fit) {
            let rect = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), row.w + TEXT_H));
            if ui.is_rect_visible(rect) {
                for i in first..count.min(first + row.fit) {
                    card(self, ui, row.card(rect.min, i - first), i);
                }
            }
            ui.allocate_space(rect.size());
            ui.add_space(14.0);
        }
    }
}

/// With the arrows or the wheel. Returns the offset.
fn rail_scroll(ui: &mut Ui, head: Rect, rect: Rect, id: Id, count: usize, row: CardRow) -> f32 {
    let step = row.step();
    let most = count.saturating_sub(row.fit) as f32 * step;
    let (mut x, mut to): (Spring, f32) = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    to = to.clamp(0.0, most);
    if most > 0.0 {
        let back = rail_arrow(ui, pos2(head.right() - 49.0, head.center().y), -1.0, to > 1.0, id.with(0usize));
        let on = rail_arrow(ui, pos2(head.right() - 15.0, head.center().y), 1.0, to < most - 1.0, id.with(1usize));
        if back || on {
            // keep one card in view
            let by = row.fit.saturating_sub(1).max(1) as f32;
            to = (((to / step).round() + if on { by } else { -by }) * step).clamp(0.0, most);
        }
    }
    let wheel = if ui.rect_contains_pointer(rect) { ui.input(|i| i.smooth_scroll_delta.x) } else { 0.0 };
    if wheel != 0.0 {
        to = (to - wheel).clamp(0.0, most);
        x = Spring::at(to);
    }
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    if x.pull(to, 220.0, 30.0, dt) {
        ui.ctx().request_repaint();
    }
    ui.data_mut(|d| d.insert_temp(id, (x, to)));
    x.x.round()
}

/// `dir` is -1 or 1. `on`: there's more that way.
fn rail_arrow(ui: &mut Ui, c: Pos2, dir: f32, on: bool, id: Id) -> bool {
    let r = Rect::from_center_size(c, vec2(30.0, 30.0));
    let resp = ui.interact(r, id, if on { Sense::click() } else { Sense::hover() });
    let t = hover_t(ui, id, on && resp.hovered());
    if t > 0.0 {
        ui.painter().circle_filled(c, 15.0, tone().raised.gamma_multiply(t));
    }
    let col = if on { lerp_color(tone().dim, TEXT, t) } else { tone().lifted };
    describe(&resp, if dir < 0.0 { "Back" } else { "More" });
    let tip = c + vec2(2.5 * dir, 0.0);
    let arm = vec2(-5.0 * dir, 5.0);
    ui.painter().line(vec![tip + arm, tip, tip + vec2(arm.x, -arm.y)], Stroke::new(1.6, col));
    on && resp.on_hover_cursor(CursorIcon::PointingHand).clicked()
}
