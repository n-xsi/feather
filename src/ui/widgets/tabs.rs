//! Tabs.

use crate::ui::prelude::*;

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
