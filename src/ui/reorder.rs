//! Dragging rows to another place.

use crate::ui::prelude::*;

/// Dragging for a list of rows laid out top to bottom. `started` is the row whose drag began this
/// frame. While dragging, a line shows where the row will land; when it's dropped, returns where it
/// was and where it goes.
pub fn reorder(ui: &mut Ui, rows: &[Rect], started: Option<usize>, salt: &str) -> Option<(usize, usize)> {
    let key = Id::unique(("reorder", salt));
    if let Some(i) = started {
        ui.data_mut(|d| d.insert_temp(key, i));
    }
    let from = ui.data(|d| d.get_temp::<usize>(key))?;
    let (pointer, down) = ui.input(|i| (i.pointer.latest_pos(), i.pointer.primary_down()));
    let gone = from >= rows.len();
    if gone || !down {
        ui.data_mut(|d| d.remove::<usize>(key));
    }
    if gone {
        return None;
    }
    // Where it would go: before the first row whose middle is below the pointer.
    let slot = pointer.map_or(from, |p| rows.iter().take_while(|r| r.center().y < p.y).count());
    let to = if slot > from { slot - 1 } else { slot };
    if !down {
        return (to != from).then_some((from, to));
    }
    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    if to != from {
        let y = if slot == 0 { rows[0].top() } else { rows[slot - 1].bottom() };
        let x = rows[0].x_range();
        ui.painter().hline(x.min + 6.0..=x.max - 6.0, y, Stroke::new(2.0, TEXT));
        ui.painter().circle_filled(pos2(x.min + 6.0, y), 4.0, TEXT);
    }
    ui.painter().rect_stroke(rows[from], R_CTRL, Stroke::new(1.0, tone().faint), egui::StrokeKind::Inside);
    if let Some(p) = pointer {
        scroll_near_edge(ui, p.y);
    }
    ui.ctx().request_repaint();
    None
}

/// Scroll while something is dragged near the top or bottom edge.
fn scroll_near_edge(ui: &Ui, y: f32) {
    const EDGE: f32 = 48.0;
    let clip = ui.clip_rect();
    let (above, below) = (clip.top() + EDGE - y, y - (clip.bottom() - EDGE));
    let dy = if above > 0.0 { above } else { -below.max(0.0) };
    if dy != 0.0 {
        ui.scroll_with_delta(vec2(0.0, dy * 0.4));
    }
}
