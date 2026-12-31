//! Changing a theme of the user's own: its name, and colours picked from two fields.

use crate::ui::{appearance::Colors, oklab::paint, prelude::*};
use egui::{TextureHandle, TextureOptions, epaint::RectShape};

/// What the two fields show: every hue from left to right, and from strong down to grey.
pub struct Pads {
    surfaces: TextureHandle,
    accent: TextureHandle,
}

impl Pads {
    fn new(ctx: &egui::Context) -> Self {
        let make = |name: &str, color: fn(Colors) -> Color32| {
            const SIZE: [usize; 2] = [144, 32];
            let px = (0..SIZE[0] * SIZE[1]).map(|i| {
                let hue = (i % SIZE[0]) as f32 / (SIZE[0] - 1) as f32 * 360.0;
                let strong = 1.0 - (i / SIZE[0]) as f32 / (SIZE[1] - 1) as f32;
                color(Colors { hue, color: strong, light: 0.8, accent_hue: hue, accent: strong })
            });
            ctx.load_texture(name, egui::ColorImage::new(SIZE, px.collect()), TextureOptions::LINEAR)
        };
        Pads {
            // (The surfaces themselves are too dark to tell their hues apart.)
            surfaces: make("surfaces", |c| paint(0.46, c.seed().main, 0.065 * c.color * 2.0)),
            accent: make("accent", |c| c.seed().tones().live),
        }
    }
}

impl App {
    /// What a theme of the user's own is made of. Returns where it's drawn.
    pub(super) fn theme_editor(&mut self, ui: &mut Ui, at: usize) -> Rect {
        let pads = self.settings_page.pads.get_or_insert_with(|| Pads::new(ui.ctx()));
        let pads = [pads.surfaces.id(), pads.accent.id()];
        let Some(theme) = self.look.own.get_mut(at) else { return ui.min_rect() };
        let mut remove = false;
        let card =
            Frame::new().fill(tone().hover).corner_radius(R_CARD).inner_margin(Margin::same(20)).show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let w = (ui.available_width() - 90.0).min(260.0);
                    if text_field(ui, &mut theme.name, "Name", w).lost_focus() {
                        theme.name = theme.shown_name().trim().to_owned();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        remove = btn(ui, "Delete", Look::Soft, true).clicked();
                    });
                });
                ui.add_space(18.0);
                let c = &mut theme.colors;
                let wide = ui.available_width() > 460.0;
                let w = if wide { ((ui.available_width() - 24.0) / 2.0).floor() } else { ui.available_width() };
                let (r, _) = ui
                    .allocate_exact_size(vec2(ui.available_width(), if wide { 208.0 } else { 396.0 }), Sense::hover());
                let left = Rect::from_min_size(r.min, vec2(w, 208.0));
                let right = if wide { left.translate(vec2(w + 24.0, 0.0)) } else { left.translate(vec2(0.0, 224.0)) };

                label(ui, left.min, "Background");
                let shown = paint(0.46, c.seed().main, 0.065 * c.color * 2.0);
                pad(ui, pad_rect(left), pads[0], shown, [&mut c.hue, &mut c.color], "Background colour");
                label(ui, left.min + vec2(0.0, 156.0), "Brightness");
                slider(ui, Rect::from_min_size(left.min + vec2(0.0, 180.0), vec2(w, 20.0)), &mut c.light, "Brightness");

                label(ui, right.min, "Accent");
                let shown = c.seed().tones().live;
                pad(ui, pad_rect(right), pads[1], shown, [&mut c.accent_hue, &mut c.accent], "Accent colour");
            });
        if remove {
            self.look.remove(at);
        }
        ui.add_space(20.0);
        card.response.rect
    }
}

fn pad_rect(half: Rect) -> Rect {
    Rect::from_min_size(half.min + vec2(0.0, 26.0), vec2(half.width(), 112.0))
}

fn label(ui: &Ui, at: Pos2, text: &str) {
    ui.painter().text(at, Align2::LEFT_TOP, text, semi(13.5), TEXT);
}

/// A field to pick a hue (0 to 360) and its strength (0 to 1) from, by mouse or with the arrow keys.
fn pad(ui: &mut Ui, r: Rect, field: egui::TextureId, shown: Color32, v: [&mut f32; 2], name: &str) {
    let [hue, strong] = v;
    let resp = held(ui, r, name);
    if let Some(p) = resp.interact_pointer_pos() {
        *hue = egui::remap_clamp(p.x, r.x_range(), 0.0..=360.0);
        *strong = egui::remap_clamp(p.y, r.y_range(), 1.0..=0.0);
    }
    let step = arrows(ui, &resp);
    *hue = (*hue + step.x * 4.0).clamp(0.0, 360.0);
    *strong = (*strong - step.y * 0.04).clamp(0.0, 1.0);

    let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    ui.painter().add(RectShape::filled(r, R_CTRL, Color32::WHITE).with_texture(field, uv));
    let at = pos2(egui::lerp(r.x_range(), *hue / 360.0), egui::lerp(r.y_range(), 1.0 - *strong));
    let c = at.clamp(r.min + Vec2::splat(9.0), r.max - Vec2::splat(9.0));
    knob(ui, c, shown, &resp);
}

/// A line to slide along, for a value from 0 to 1.
fn slider(ui: &mut Ui, r: Rect, v: &mut f32, name: &str) {
    let resp = held(ui, r, name);
    let line = Rect::from_center_size(r.center(), vec2(r.width() - 18.0, 4.0));
    if let Some(p) = resp.interact_pointer_pos() {
        *v = egui::remap_clamp(p.x, line.x_range(), 0.0..=1.0);
    }
    let step = arrows(ui, &resp);
    *v = (*v + (step.x - step.y) * 0.04).clamp(0.0, 1.0);
    let x = egui::lerp(line.x_range(), *v);
    ui.painter().rect_filled(line, 2, tone().lifted);
    ui.painter().rect_filled(Rect::from_min_max(line.min, pos2(x, line.bottom())), 2, tone().dim);
    knob(ui, pos2(x, line.center().y), TEXT, &resp);
}

/// Something in `r` to press and drag, which arrow keys work on too.
fn held(ui: &mut Ui, r: Rect, name: &str) -> Response {
    let resp = ui.interact(r, Id::unique(("theme-pad", name)), Sense::click_and_drag());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, name));
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// How far the arrow keys move what has the keyboard, in steps to the right and down.
fn arrows(ui: &Ui, resp: &Response) -> Vec2 {
    if !resp.has_focus() {
        return Vec2::ZERO;
    }
    let keep = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
    ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, keep));
    let n = |k: Key| ui.input(|i| i.num_presses(k)) as f32;
    vec2(n(Key::ArrowRight) - n(Key::ArrowLeft), n(Key::ArrowDown) - n(Key::ArrowUp))
}

fn knob(ui: &Ui, c: Pos2, fill: Color32, resp: &Response) {
    let r = if resp.hovered() || resp.dragged() { 8.5 } else { 7.5 };
    ui.painter().circle_filled(c, r + 1.5, Color32::from_black_alpha(70));
    ui.painter().circle(c, r, fill, Stroke::new(2.0, Color32::WHITE));
}
