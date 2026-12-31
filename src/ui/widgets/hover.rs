//! What the pointer lights up.

use crate::ui::prelude::*;

/// Set while nothing should light up (see `hover_ok`).
fn paused() -> Id {
    Id::unique("feather-no-hover")
}

/// Keep rows and cards from lighting up under the pointer, or let them again.
pub fn pause_hover(ctx: &egui::Context, pause: bool) {
    ctx.data_mut(|d| d.insert_temp(paused(), pause));
}

/// False while the wheel is moving content, so rows don't flash their hover colour as they
/// slide under a still cursor, while something is being dragged over them, and while the pointer
/// is on something that covers them.
pub fn hover_ok(ui: &Ui) -> bool {
    !ui.ctx().data(|d| d.get_temp::<bool>(paused()).unwrap_or(false))
}

/// Whether the pointer is on `rect`, and lights things up.
pub fn pointed_at(ui: &Ui, rect: Rect) -> bool {
    hover_ok(ui) && ui.rect_contains_pointer(rect)
}

/// How much something is lit by the pointer, 0..1: it fades in and out in a moment.
pub fn hover_t(ui: &Ui, id: Id, on: bool) -> f32 {
    ui.ctx().animate_bool_with_time(id.with("hover"), on, 0.12)
}

/// The background of a row or card under the pointer.
pub fn hover_fill(ui: &Ui, rect: Rect, id: Id, on: bool, r: u8, fill: Color32) {
    let t = hover_t(ui, id, on);
    if t > 0.0 {
        ui.painter().rect_filled(rect, r, fill.gamma_multiply(t));
    }
}
