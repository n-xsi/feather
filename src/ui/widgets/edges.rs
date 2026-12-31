//! Edges: fading out, rounding off, and the ring around what the keyboard is on.

use crate::ui::prelude::*;

/// Eased fade between `color` and transparent, from the top of `r` to its bottom. `solid_below` puts
/// the solid colour at the bottom.
pub fn fade(p: &Painter, r: Rect, color: Color32, solid_below: bool) {
    let steps = 16u32;
    let mut m = egui::Mesh::default();
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let c = color.gamma_multiply(smooth(if solid_below { t } else { 1.0 - t }));
        let y = egui::lerp(r.top()..=r.bottom(), t);
        m.colored_vertex(pos2(r.left(), y), c);
        m.colored_vertex(pos2(r.right(), y), c);
        if i > 0 {
            let n = i * 2;
            m.add_triangle(n - 2, n - 1, n);
            m.add_triangle(n - 1, n + 1, n);
        }
    }
    p.add(m);
}

/// Soft edges for a list that scrolls on the frame itself: where there's more, it fades out.
pub fn soft_edges<R>(ui: &Ui, out: &egui::scroll_area::ScrollAreaOutput<R>) {
    const FADE: f32 = 26.0;
    let (r, y) = (out.inner_rect, out.state.clamped_offset().y);
    let below = out.content_size.y - r.height() - y;
    let edge = |r: Rect, more: f32, below: bool| {
        if more > 0.5 {
            let back = frame_at(ui.ctx().content_rect(), r.center());
            fade(ui.painter(), r, back.gamma_multiply((more / FADE).min(1.0)), below);
        }
    };
    edge(Rect::from_min_size(r.min, vec2(r.width(), FADE)), y, false);
    edge(Rect::from_min_max(pos2(r.left(), r.bottom() - FADE), r.max), below, true);
}

/// Cover the corners outside a rounded rect, where a picture reaches its edges. `back` is the
/// colour behind the rect at a point.
pub fn round_corners(p: &Painter, rect: Rect, r: f32, back: impl Fn(Pos2) -> Color32) {
    const STEPS: u32 = 10;
    for (corner, dir) in [
        (rect.left_top(), vec2(1.0, 1.0)),
        (rect.right_top(), vec2(-1.0, 1.0)),
        (rect.left_bottom(), vec2(1.0, -1.0)),
        (rect.right_bottom(), vec2(-1.0, -1.0)),
    ] {
        let c = corner + dir * r;
        let mut m = egui::Mesh::default();
        m.colored_vertex(corner, back(corner));
        for i in 0..=STEPS {
            let a = i as f32 / STEPS as f32 * std::f32::consts::FRAC_PI_2;
            let out = vec2(-a.cos() * dir.x, -a.sin() * dir.y);
            let edge = c + out * (r + 0.5);
            m.colored_vertex(edge, back(edge));
            m.colored_vertex(c + out * (r - 0.5), Color32::TRANSPARENT);
            if i > 0 {
                let (a, b) = (2 * i - 1, 2 * i + 1);
                m.add_triangle(0, a, b);
                m.add_triangle(a, a + 1, b);
                m.add_triangle(a + 1, b + 1, b);
            }
        }
        p.add(m);
    }
}

/// A ring around what the keyboard is on. (Text fields show it themselves.)
pub fn focus_ring(ctx: &egui::Context) {
    let Some(resp) = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)) else { return };
    if resp.sense.senses_click() && !ctx.text_edit_focused() {
        let p = ctx.layer_painter(resp.layer_id).with_clip_rect(ctx.content_rect());
        let r = resp.rect.expand(2.0);
        let round = (r.height() / 2.0).min(12.0) as u8;
        p.rect_stroke(r, round, Stroke::new(2.0, TEXT), egui::StrokeKind::Outside);
    }
}
