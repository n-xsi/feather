//! Drawing frosted glass: a panel, and the line of light around it and around what's on it.

use super::{NOW, texture, vertex};
use crate::ui::widgets::rings;
use eframe::egui::{Color32, Mesh, Painter, Rect, TextureId, epaint::Vertex, epaint::WHITE_UV};

/// A panel in a window filling `full`, `alpha` strong.
pub fn pane(p: &Painter, full: Rect, r: Rect, round: f32, alpha: f32) {
    let Some(tex) = texture(true) else { return };
    NOW.with_borrow_mut(|n| n.iter_mut().for_each(|n| n.panels.push(r)));
    let half = 0.5 / p.pixels_per_point();
    let mesh = Mesh::with_texture(tex);
    p.add(rings(mesh, r, round, &[-half, half], true, |at, _, d| {
        vertex(full, at, true, if d < 0.0 { 0.0 } else { alpha })
    }));
}

/// A thin line of light around a panel, or around something on one. Light comes from above, so it's
/// brightest along the top.
pub fn line(p: &Painter, r: Rect, round: f32) {
    let px = 1.0 / p.pixels_per_point();
    let mesh = Mesh::with_texture(TextureId::default());
    p.add(rings(mesh, r, round, &[-0.5 * px, 0.5 * px, 1.5 * px], false, |pos, out, d| {
        let bright = 0.12 + if out.y < 0.0 { 0.18 } else { 0.07 } * out.y * out.y;
        let on = d > 0.0 && d < px;
        Vertex { pos, uv: WHITE_UV, color: Color32::WHITE.gamma_multiply(if on { bright } else { 0.0 }) }
    }));
}
