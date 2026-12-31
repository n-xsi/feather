//! Marks drawn by hand rather than from the icon font.

use crate::ui::prelude::*;

/// How high the app's mark is when its bars are `apart` from each other. They're sharp wherever that
/// is a whole number of pixels.
pub fn mark_height(apart: f32) -> f32 {
    apart / 0.1569
}

/// The app's mark (assets/mark.svg), 0.8 as wide as it's high. It never takes the cover's colour.
pub fn mark(p: &Painter, c: Pos2, apart: f32) {
    p.text(c, Align2::CENTER_CENTER, "F", mark_font(mark_height(apart)), TEXT);
}

/// The mark, in the same place, with the app's name beside it (assets/logo.svg).
pub fn logo(p: &Painter, c: Pos2, apart: f32) {
    let height = mark_height(apart);
    p.text(c - vec2(height * 0.495, 0.0), Align2::LEFT_CENTER, "L", mark_font(height), TEXT);
}

/// Liked Songs' cover, where there's only room for a heart.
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

/// Bars that dance while a song plays (`t` is the time), and rest while it's paused.
fn eq_bars(p: &Painter, c: Pos2, t: Option<f64>) {
    for (i, (speed, ph)) in [(6.1f64, 0.0f64), (7.9, 1.7), (5.3, 3.1), (7.1, 4.4)].iter().enumerate() {
        let level = t.map_or(0.12, |t| ((t * speed + ph).sin() * 0.5 + 0.5) as f32);
        let h = 3.0 + 9.0 * level;
        let x = c.x - 6.0 + i as f32 * 4.0;
        p.rect_filled(Rect::from_center_size(pos2(x, c.y), vec2(2.0, h)), 1.0, tone().live);
    }
}

/// `eq_bars` for the song on now, moving only while it plays.
pub fn playing_bars(ui: &Ui, c: Pos2, playing: bool) {
    eq_bars(ui.painter(), c, playing.then(|| ui.input(|i| i.time)));
    if playing {
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }
}

/// Two columns of dots: the handle of a row that can be dragged.
pub fn drag_dots(p: &Painter, c: Pos2, col: Color32) {
    for dx in [-2.5, 2.5] {
        for dy in [-5.0, 0.0, 5.0] {
            p.circle_filled(c + vec2(dx, dy), 1.3, col);
        }
    }
}
