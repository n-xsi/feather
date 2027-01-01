use crate::ui::prelude::*;

/// See `hover_ok`
fn paused() -> Id {
    Id::unique("feather-no-hover")
}

pub fn pause_hover(ctx: &egui::Context, pause: bool) {
    ctx.data_mut(|d| d.insert_temp(paused(), pause));
}

/// False while scrolling, or rows would flash as they slide under the pointer. Also while something
/// is dragged, and under a menu.
pub fn hover_ok(ui: &Ui) -> bool {
    !ui.ctx().data(|d| d.get_temp::<bool>(paused()).unwrap_or(false))
}

/// Hovered, and `hover_ok`
pub fn pointed_at(ui: &Ui, rect: Rect) -> bool {
    hover_ok(ui) && ui.rect_contains_pointer(rect)
}

/// 0..1, fades in and out
pub fn hover_t(ui: &Ui, id: Id, on: bool) -> f32 {
    ui.ctx().animate_bool_with_time(id.with("hover"), on, 0.12)
}

pub fn hover_fill(ui: &Ui, rect: Rect, id: Id, on: bool, r: u8, fill: Color32) {
    let t = hover_t(ui, id, on);
    if t > 0.0 {
        ui.painter().rect_filled(rect, r, fill.gamma_multiply(t));
    }
}
