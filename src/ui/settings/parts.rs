//! What settings are laid out with.

use crate::ui::prelude::*;

/// Settings that belong together, with an optional heading.
pub(super) fn section(ui: &mut Ui, title: &str, rows: impl FnOnce(&mut Ui)) {
    if !title.is_empty() {
        ui.label(egui::RichText::new(title).font(heavy(17.0)));
        ui.add_space(4.0);
    }
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.set_width(ui.available_width());
        rows(ui);
    });
    ui.add_space(34.0);
}

/// One setting: a title and description on the left, its control on the right. Rows after the
/// first in a section get a dividing line.
pub fn setting_row(ui: &mut Ui, title: &str, desc: &str, control: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    if ui.cursor().top() > ui.min_rect().top() + 1.0 {
        let left = ui.min_rect().left();
        ui.painter().hline(left..=left + w, ui.cursor().top(), Stroke::new(1.0, tone().line));
    }
    // The text gets what the controls leave (as wide as they were last frame).
    let ctl_id = Id::unique(("setting-controls", title));
    let ctl_w: f32 = ui.data(|d| d.get_temp(ctl_id)).unwrap_or(w * 0.4);
    // Controls that would squeeze it go below it instead.
    let below = w - ctl_w - 32.0 < 220.0 && ctl_w > 0.0;
    let text_w = if below { w } else { (w - ctl_w - 32.0).min(520.0) };
    let text = |ui: &mut Ui| {
        ui.vertical(|ui| {
            ui.set_max_width(text_w);
            ui.add_space(if desc.is_empty() { 18.0 } else { 14.0 });
            ui.label(wrap_galley(ui, title, semi(14.5), TEXT, text_w, 2));
            if !desc.is_empty() {
                ui.add_space(1.0);
                ui.label(wrap_galley(ui, desc, body(13.5), tone().dim, text_w, 8));
            }
            ui.add_space(if desc.is_empty() { 18.0 } else { 15.0 });
        });
    };
    let controls = |ui: &mut Ui, layout: egui::Layout| {
        let room = ui.available_width();
        ui.with_layout(layout, |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            control(ui);
            let used = room - ui.available_width();
            ui.data_mut(|d| d.insert_temp(ctl_id, used));
        });
    };
    if below {
        text(ui);
        ui.allocate_ui(vec2(w, 36.0), |ui| controls(ui, egui::Layout::right_to_left(egui::Align::Center)));
        ui.add_space(14.0);
    } else {
        ui.horizontal(|ui| {
            ui.set_min_height(56.0);
            text(ui);
            controls(ui, egui::Layout::right_to_left(egui::Align::Center));
        });
    }
}

/// An on/off switch.
pub(super) fn toggle(ui: &mut Ui, on: &mut bool, label: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(44.0, 26.0), Sense::hover());
    let id = Id::unique(("toggle", label));
    let resp = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if resp.clicked() {
        *on = !*on;
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Switch, true, *on, label));
    let t = smooth(ui.ctx().animate_bool_with_time(id.with("on"), *on, 0.14));
    let off = lerp_color(tone().raised, tone().lifted, 0.5 + 0.5 * hover_t(ui, id, resp.hovered()));
    ui.painter().rect_filled(r, 13, lerp_color(off, TEXT, t));
    let x = egui::lerp(r.left() + 13.0..=r.right() - 13.0, t);
    ui.painter().circle_filled(pos2(x, r.center().y), 9.0, lerp_color(tone().dim, INK, t));
}
