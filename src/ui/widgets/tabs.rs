//! Tabs and segmented controls.

use crate::ui::{prelude::*, surface::edge};

/// Tabs as plain words, with a line that slides to the one that's open. Returns the index clicked.
/// They wrap where the page is too narrow for them.
pub fn tabs(ui: &mut Ui, labels: &[&str], selected: usize, salt: &str) -> Option<usize> {
    const ROW: f32 = 36.0;
    let w = ui.available_width();
    let sizes: Vec<Vec2> =
        labels.iter().map(|l| ui.painter().layout_no_wrap((*l).to_owned(), semi(15.0), TEXT).size()).collect();
    // Closer together before they wrap.
    let free = w - sizes.iter().map(|s| s.x).sum::<f32>();
    let gap = (free / (labels.len().max(2) - 1) as f32).floor().clamp(14.0, 26.0);
    let mut at = Vec::with_capacity(labels.len());
    let (mut x, mut row) = (0.0, 0.0);
    for size in sizes {
        if x > 0.0 && x + size.x > w {
            (x, row) = (0.0, row + ROW);
        }
        at.push((vec2(x, row), size));
        x += size.x + gap;
    }
    let (bar, _) = ui.allocate_exact_size(vec2(w, row + ROW), Sense::hover());
    let mut out = None;
    for (i, (label, (offset, size))) in labels.iter().zip(&at).enumerate() {
        let r = Rect::from_min_size(bar.min + *offset, vec2(size.x, ROW));
        let id = Id::unique((salt, i));
        let resp = ui.interact(r.expand2(vec2(7.0, 0.0)), id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let lit = if i == selected { 1.0 } else { hover_t(ui, id, resp.hovered()) };
        let col = lerp_color(tone().dim, TEXT, lit);
        ui.painter().text(pos2(r.left(), r.center().y - 2.0), Align2::LEFT_CENTER, *label, semi(15.0), col);
        describe(&resp, label);
        if resp.clicked() && i != selected {
            out = Some(i);
        }
    }
    if let Some((offset, size)) = at.get(selected) {
        // Slides along its own row only.
        let id = Id::unique((salt, "line", offset.y as i32));
        let x = ui.ctx().animate_value_with_time(id.with("x"), offset.x, 0.16);
        let w = ui.ctx().animate_value_with_time(id.with("w"), size.x, 0.16);
        let line = Rect::from_min_size(bar.min + vec2(x, offset.y + ROW - 4.0), vec2(w, 2.0));
        ui.painter().rect_filled(line, 1, TEXT);
    }
    out
}

/// A segmented control.
pub fn segments<T: Copy + PartialEq>(ui: &mut Ui, cur: &mut T, all: &[(T, &str)], salt: &str) {
    const H: f32 = 36.0;
    let widths = segment_widths(ui, all);
    let (r, _) = ui.allocate_exact_size(vec2(widths.iter().sum(), H), Sense::hover());
    ui.painter().rect_filled(r, R_CTRL, tone().raised);
    edge(ui, r, R_CTRL);
    let id = Id::unique(("segments", salt));
    let at = all.iter().position(|(v, _)| v == cur).unwrap_or(0);
    let left = r.left() + ui.ctx().animate_value_with_time(id, widths[..at].iter().sum(), 0.14);
    let w = ui.ctx().animate_value_with_time(id.with("w"), widths[at], 0.14);
    let field = Rect::from_min_size(pos2(left, r.top()), vec2(w, H)).shrink(3.0);
    ui.painter().rect_filled(field, R_CTRL - 3, tone().lifted);
    edge(ui, field, R_CTRL - 3);
    let mut x = r.left();
    for ((v, label), w) in all.iter().zip(&widths) {
        let part = Rect::from_min_size(pos2(x, r.top()), vec2(*w, H));
        x += w;
        let on = v == cur;
        let resp = ui.interact(part, id.with(*label), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let lit = if on { 1.0 } else { hover_t(ui, resp.id, resp.hovered()) };
        let col = lerp_color(tone().dim, TEXT, lit);
        ui.painter().text(part.center(), Align2::CENTER_CENTER, *label, semi(13.5), col);
        resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, *label));
        if resp.clicked() {
            *cur = *v;
        }
    }
}

pub fn segments_fit<T>(ui: &Ui, all: &[(T, &str)]) -> bool {
    segment_widths(ui, all).iter().sum::<f32>() <= ui.available_width()
}

fn segment_widths<T>(ui: &Ui, all: &[(T, &str)]) -> Vec<f32> {
    all.iter().map(|(_, label)| text_width(ui, label, semi(13.5)) + 28.0).collect()
}

/// Keeps the scroll position when switching to a shorter tab, by padding the page until you scroll
/// back up.
#[derive(Default)]
pub struct Stay {
    least: f32,
}

impl Stay {
    /// Call this last, with the page's own `ui`.
    pub fn keep(&mut self, ui: &mut Ui, switched: bool) {
        let top = ui.min_rect().top();
        // 0.1 less, otherwise a page that fits exactly gets a scroll bar
        let seen = ui.clip_rect().bottom() - top - PAGE_END - 0.1;
        if switched || seen < self.least - 1.0 {
            self.least = seen;
        }
        ui.expand_to_include_y(top + self.least);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns the scroll offset and whether there's anything to scroll.
    fn draw(ctx: &egui::Context, stay: &mut Stay, long: f32, switched: bool, to: Option<f32>) -> (f32, bool) {
        let window = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0));
        let mut seen = (0.0, false);
        let input = egui::RawInput { screen_rect: Some(window), ..Default::default() };
        let drawn = ctx.run_ui(input, |ui| {
            let mut area = egui::ScrollArea::vertical().auto_shrink([false, false]);
            if let Some(y) = to {
                area = area.vertical_scroll_offset(y);
            }
            let out = area.show(ui, |ui| {
                ui.scope(|ui| {
                    ui.allocate_space(vec2(100.0, long));
                    stay.keep(ui, switched);
                });
                ui.add_space(PAGE_END - ui.spacing().item_spacing.y);
            });
            seen = (out.state.clamped_offset().y, out.content_size.y > out.inner_rect.height());
        });
        drawn.drop_without_applying_deltas();
        seen
    }

    #[test]
    fn shorter_tab_keeps_scroll_position() {
        let (ctx, mut stay) = (egui::Context::default(), Stay::default());
        draw(&ctx, &mut stay, 3000.0, false, Some(500.0));
        for frame in 0..5 {
            let (at, _) = draw(&ctx, &mut stay, 100.0, frame == 0, None);
            assert!((at - 500.0).abs() < 0.2, "{at}");
        }
        // the padding goes away when scrolling up
        draw(&ctx, &mut stay, 100.0, false, Some(200.0));
        let (at, _) = draw(&ctx, &mut stay, 100.0, false, Some(400.0));
        assert!((at - 200.0).abs() < 0.2, "{at}");
        draw(&ctx, &mut stay, 100.0, false, Some(0.0));
        assert_eq!(draw(&ctx, &mut stay, 100.0, false, None), (0.0, false));
    }
}
