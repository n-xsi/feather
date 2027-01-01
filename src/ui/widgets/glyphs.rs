//! Things that aren't in the icon font.

use crate::ui::prelude::*;

/// The height for bars that are `apart`. They're sharp if that's a whole number of pixels.
pub fn mark_height(apart: f32) -> f32 {
    apart / 0.1569
}

/// assets/mark.svg, 0.8 times as wide as it's high. Never in the cover's colour.
pub fn mark(p: &Painter, c: Pos2, apart: f32) {
    p.text(c, Align2::CENTER_CENTER, "F", mark_font(mark_height(apart)), TEXT);
}

/// assets/logo.svg, with the mark in the same place
pub fn logo(p: &Painter, c: Pos2, apart: f32) {
    let height = mark_height(apart);
    p.text(c - vec2(height * 0.495, 0.0), Align2::LEFT_CENTER, "L", mark_font(height), TEXT);
}

/// Just a heart, for small sizes
pub fn liked_art(p: &Painter, rect: Rect, r: u8) {
    p.rect_filled(rect, r, tone().lifted);
    p.text(rect.center(), Align2::CENTER_CENTER, ic::HEART_FILL, icon(rect.height() * 0.4), TEXT);
}

pub fn play_glyph(p: &Painter, c: Pos2, s: f32, playing: bool, col: Color32) {
    if playing {
        let bw = s * 0.32;
        let gap = s * 0.3;
        for dx in [-(gap / 2.0 + bw / 2.0), gap / 2.0 + bw / 2.0] {
            p.rect_filled(Rect::from_center_size(c + vec2(dx, 0.0), vec2(bw, s * 1.1)), 1.5, col);
        }
    } else {
        let pts = vec![c + vec2(-s * 0.38, -s * 0.58), c + vec2(-s * 0.38, s * 0.58), c + vec2(s * 0.62, 0.0)];
        p.add(egui::Shape::convex_polygon(pts, col, Stroke::NONE));
    }
}

pub fn spinner(p: &Painter, c: Pos2, r: f32, t: f64, col: Color32) {
    let start = (t * 6.0) as f32;
    let pts: Vec<Pos2> = (0..=20)
        .map(|i| {
            let a = start + i as f32 / 20.0 * std::f32::consts::PI * 1.4;
            c + vec2(a.cos(), a.sin()) * r
        })
        .collect();
    p.add(egui::Shape::line(pts, Stroke::new(2.0, col)));
}

/// `t` is the time, none while paused.
fn eq_bars(p: &Painter, c: Pos2, t: Option<f64>) {
    for (i, (speed, ph)) in [(6.1f64, 0.0f64), (7.9, 1.7), (5.3, 3.1), (7.1, 4.4)].iter().enumerate() {
        let level = t.map_or(0.12, |t| ((t * speed + ph).sin() * 0.5 + 0.5) as f32);
        let h = 3.0 + 9.0 * level;
        let x = c.x - 6.0 + i as f32 * 4.0;
        p.rect_filled(Rect::from_center_size(pos2(x, c.y), vec2(2.0, h)), 1.0, tone().live);
    }
}

pub fn playing_bars(ui: &Ui, c: Pos2, playing: bool) {
    eq_bars(ui.painter(), c, playing.then(|| ui.input(|i| i.time)));
    if playing {
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }
}

/// A lock over the edge of the profile picture, for private mode
pub fn private_dot(p: &Painter, c: Pos2, shown: f32) {
    if shown == 0.0 {
        return;
    }
    let ink = INK.gamma_multiply(shown);
    p.circle_filled(c, 9.0, tone().page.gamma_multiply(shown));
    p.circle_filled(c, 7.5, TEXT.gamma_multiply(shown));
    p.rect_filled(Rect::from_center_size(c + vec2(0.0, 1.5), vec2(7.0, 5.0)), 1.0, ink);
    let arc = (0..=12).map(|i| {
        let a = std::f32::consts::PI * (1.0 + i as f32 / 12.0);
        vec2(a.cos() * 2.1, a.sin() * 2.1 - 1.6)
    });
    let shackle = std::iter::once(vec2(-2.1, -0.5)).chain(arc).chain([vec2(2.1, -0.5)]).map(|v| c + v);
    p.add(egui::Shape::line(shackle.collect(), Stroke::new(1.2, ink)));
}

/// Drag handle
pub fn drag_dots(p: &Painter, c: Pos2, col: Color32) {
    for dx in [-2.5, 2.5] {
        for dy in [-5.0, 0.0, 5.0] {
            p.circle_filled(c + vec2(dx, dy), 1.3, col);
        }
    }
}
