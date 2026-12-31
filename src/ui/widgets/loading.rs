//! What stands in for things while they load.

use crate::ui::{cards::CardRow, prelude::*};

/// Stands in for something that's loading: a shape in its place, breathing slowly.
pub fn bone(ui: &Ui, rect: Rect, r: u8) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let t = ui.input(|i| i.time);
    let level = 0.7 + 0.3 * (t * 2.4 - rect.left() as f64 * 0.003).sin() as f32;
    ui.painter().rect_filled(rect, r, tone().raised.gamma_multiply(level));
    ui.ctx().request_repaint_after(Duration::from_millis(50));
}

/// `n` song rows that are loading.
pub fn bone_rows(ui: &mut Ui, n: usize) {
    let w = ui.available_width();
    for i in 0..n {
        let (r, _) = ui.allocate_exact_size(vec2(w, ROW_H), Sense::hover());
        let x = r.left() + 56.0;
        let share = [0.34, 0.26, 0.40, 0.22, 0.30][i % 5];
        bone(ui, Rect::from_min_size(pos2(x, r.center().y - 15.0), vec2(w * share, 12.0)), 6);
        bone(ui, Rect::from_min_size(pos2(x, r.center().y + 5.0), vec2(w * share * 0.6, 10.0)), 5);
    }
}

/// Rows of cards that are loading.
pub fn bone_cards(ui: &mut Ui, rows: usize) {
    let row = CardRow::of(ui.available_width());
    for _ in 0..rows {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), row.w + 60.0), Sense::hover());
        for i in 0..row.fit {
            let at = row.card(r.min, i).min;
            bone(ui, Rect::from_min_size(at, vec2(row.w, row.w)), R_CARD);
            bone(ui, Rect::from_min_size(at + vec2(0.0, row.w + 12.0), vec2(row.w * 0.7, 12.0)), 6);
        }
    }
}
