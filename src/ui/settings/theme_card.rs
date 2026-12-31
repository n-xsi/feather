//! A theme to pick: a small window in its colours, with its name below.

use crate::ui::{appearance::Colors, glass, oklab::paint, prelude::*, window::frame_between};
use egui::{Mesh, epaint::WHITE_UV};

/// Height of the name below the window.
pub const LABEL_H: f32 = 32.0;

/// A theme's card. Returns whether it was picked.
pub fn theme_card(ui: &mut Ui, r: Rect, key: &str, name: &str, on: bool, theme: Colors) -> bool {
    card(ui, r, key, name, on, |p, r| mini_window(p, r, theme.seed()))
}

/// The card for colours that follow the music: a window in those of three covers.
pub fn music_card(ui: &mut Ui, r: Rect, name: &str, on: bool) -> bool {
    card(ui, r, name, name, on, |p, r| {
        for (i, hue) in [20.0, 160.0, 255.0].into_iter().enumerate() {
            let theme = Colors { hue, color: 0.9, light: 0.8, accent_hue: hue, accent: 0.8 };
            let part = |i: usize| (r.left() + r.width() * i as f32 / 3.0).round();
            let clip = Rect::from_min_max(pos2(part(i), r.top()), pos2(part(i + 1), r.bottom()));
            mini_window(&p.with_clip_rect(clip.intersect(p.clip_rect())), r, theme.seed());
        }
    })
}

/// Where another one can be made.
pub fn new_card(ui: &mut Ui, r: Rect, label: &str) -> bool {
    card(ui, r, label, label, false, |p, r| {
        p.rect_filled(r, R_CARD, tone().hover);
        p.text(r.center(), Align2::CENTER_CENTER, ic::ADD, icon(17.0), tone().dim);
    })
}

fn card(ui: &mut Ui, r: Rect, key: &str, name: &str, on: bool, draw: impl FnOnce(&Painter, Rect)) -> bool {
    let resp = ui.interact(r, Id::unique(("theme", key)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    let window = Rect::from_min_max(r.min, r.max - vec2(0.0, LABEL_H));
    draw(ui.painter(), window);
    // A ring around the one that's picked, and a fainter one under the pointer.
    let lit = hover_t(ui, resp.id, resp.hovered());
    let ring = Stroke::new(2.0, if on { TEXT } else { tone().dim.gamma_multiply(0.45 * lit) });
    ui.painter().rect_stroke(window.expand(4.0), R_CARD + 4, ring, egui::StrokeKind::Inside);
    let col = if on { TEXT } else { lerp_color(tone().dim, TEXT, lit) };
    let g = line_galley(ui, name, semi(13.5), col, r.width() - 4.0);
    ui.painter().galley(pos2(r.left() + 2.0, r.bottom() - 4.0 - g.size().y), g, col);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, name));
    resp.clicked()
}

/// A small Feather in the style that's on: the frame with its sidebar, a page and the player bar.
fn mini_window(p: &Painter, r: Rect, theme: Seed) {
    let (glass, mut t) = (glass::on(), theme.tones());
    if glass {
        // About the lightest and the darkest place behind the panels, and what panels add to them.
        let back = |l: f32, hue: [f32; 2]| paint(l + theme.level, hue, 0.085 * hue[0].hypot(hue[1]).min(1.3));
        let (frame, page) = ([back(0.34, theme.main), back(0.20, theme.other)], Color32::from_white_alpha(18));
        t = Tones { frame, page, ..theme.on_glass() };
    }
    let half = 0.5 / p.pixels_per_point();
    p.add(rings(Mesh::default(), r, R_CARD as f32, &[-half, half], true, |pos, _, d| {
        let along = (pos - r.min) / r.size();
        let color = if d < 0.0 { Color32::TRANSPARENT } else { frame_between(t.frame, (along.x + along.y) / 2.0) };
        egui::epaint::Vertex { pos, uv: WHITE_UV, color }
    }));

    let (w, h) = (r.width(), r.height());
    let at = |x: f32, y: f32| r.min + vec2(x * w, y * h);
    let line = |x: f32, y: f32, long: f32, thick: f32, col: Color32| {
        p.rect_filled(Rect::from_min_size(at(x, y), vec2(long * w, thick)), (thick / 2.0) as u8, col);
    };
    let panel = |r: Rect| {
        p.rect_filled(r, 6, t.page);
        if glass {
            p.rect_stroke(r, 6, Stroke::new(1.0, Color32::from_white_alpha(38)), egui::StrokeKind::Inside);
        }
    };
    // The sidebar, which has a panel only if that's of glass.
    if glass {
        panel(Rect::from_min_max(at(0.025, 0.06), at(0.25, 0.75)));
    }
    line(0.06, 0.12, 0.10, 5.0, TEXT);
    p.rect_filled(Rect::from_min_max(at(0.04, 0.225), at(0.24, 0.325)), 3, t.raised);
    for (i, long) in [0.09, 0.12, 0.07, 0.11, 0.08].into_iter().enumerate() {
        line(0.06, 0.26 + i as f32 * 0.105, long, 3.0, t.dim.gamma_multiply(if i == 0 { 1.0 } else { 0.6 }));
    }
    // The page: a title, covers and two songs, one of them on now.
    panel(Rect::from_min_max(at(0.27, 0.06), at(0.965, 0.75)));
    line(0.32, 0.15, 0.22, 5.0, TEXT);
    for (i, fill) in [t.lifted, t.raised, t.lifted, t.raised].into_iter().enumerate() {
        let x = 0.32 + i as f32 * 0.152;
        p.rect_filled(Rect::from_min_size(at(x, 0.27), vec2(0.13 * w, 0.13 * w)), 4, fill);
    }
    line(0.32, 0.575, 0.19, 3.0, t.live);
    line(0.32, 0.655, 0.25, 3.0, t.dim.gamma_multiply(0.6));
    // The player bar.
    let bar = Rect::from_min_max(at(if glass { 0.025 } else { 0.035 }, 0.80), at(0.965, 0.945));
    panel(bar);
    line(0.075, 0.86, 0.16, 3.0, TEXT.gamma_multiply(0.85));
    p.circle_filled(bar.center(), 0.05 * h, TEXT);
    line(0.64, 0.86, 0.27, 3.0, t.lifted);
    line(0.64, 0.86, 0.13, 3.0, t.live);
}
