use crate::ui::{prelude::*, surface::Backdrop};
use egui::{Mesh, epaint::Vertex};
use std::f32::consts::FRAC_PI_2;

/// Fades what's in `r` into `back`. `strong` is the most it covers, which is at the bottom with
/// `solid_below`, else at the top.
pub fn fade(p: &Painter, r: Rect, back: Backdrop, strong: f32, solid_below: bool) {
    const DOWN: u32 = 16;
    const ACROSS: u32 = 6;
    let mut m = Mesh::with_texture(back.texture());
    for i in 0..=DOWN {
        let t = i as f32 / DOWN as f32;
        let a = strong * smooth(if solid_below { t } else { 1.0 - t });
        for j in 0..=ACROSS {
            let x = egui::lerp(r.x_range(), j as f32 / ACROSS as f32);
            m.vertices.push(back.vertex(pos2(x, egui::lerp(r.y_range(), t)), a));
            if i > 0 && j > 0 {
                let n = i * (ACROSS + 1) + j;
                m.add_triangle(n - ACROSS - 2, n - ACROSS - 1, n - 1);
                m.add_triangle(n - ACROSS - 1, n, n - 1);
            }
        }
    }
    p.add(m);
}

/// For lists in the sidebar and the column. Fades where there's more to scroll.
pub fn soft_edges<R>(ui: &Ui, out: &egui::scroll_area::ScrollAreaOutput<R>) {
    fade_edges(ui, out, 26.0, Backdrop::side(ui.ctx()));
}

/// `back` is what's behind the list.
pub fn fade_edges<R>(ui: &Ui, out: &egui::scroll_area::ScrollAreaOutput<R>, size: f32, back: Backdrop) {
    let (r, y) = (out.inner_rect, out.state.clamped_offset().y);
    let below = out.content_size.y - r.height() - y;
    // glass has round corners there, and the list doesn't reach them
    let r = if matches!(back, Backdrop::Glass(_)) { r.shrink2(vec2(4.0, 0.0)) } else { r };
    let edge = |r: Rect, more: f32, below: bool| {
        if more > 0.5 {
            fade(ui.painter(), r, back, (more / size).min(1.0), below);
        }
    };
    edge(Rect::from_min_size(r.min, vec2(r.width(), size)), y, false);
    edge(Rect::from_min_max(pos2(r.left(), r.bottom() - size), r.max), below, true);
}

/// Covers the corners of a picture. `back` is what's behind it.
pub fn round_corners(p: &Painter, rect: Rect, r: f32, back: Backdrop) {
    const STEPS: u32 = 10;
    for (corner, dir) in [
        (rect.left_top(), vec2(1.0, 1.0)),
        (rect.right_top(), vec2(-1.0, 1.0)),
        (rect.left_bottom(), vec2(1.0, -1.0)),
        (rect.right_bottom(), vec2(-1.0, -1.0)),
    ] {
        let c = corner + dir * r;
        let mut m = Mesh::with_texture(back.texture());
        m.vertices.push(back.vertex(corner, 1.0));
        for i in 0..=STEPS {
            let a = i as f32 / STEPS as f32 * FRAC_PI_2;
            let out = vec2(-a.cos() * dir.x, -a.sin() * dir.y);
            m.vertices.push(back.vertex(c + out * (r + 0.5), 1.0));
            m.vertices.push(back.vertex(c + out * (r - 0.5), 0.0));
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

/// Adds a rounded rect to a mesh, as rings at `depths` inside its edge (`round` at most). `vertex`
/// gets the position, the direction out of the rect and the depth. `fill` closes the innermost
/// ring.
pub fn rings(
    mut m: Mesh,
    r: Rect,
    round: f32,
    depths: &[f32],
    fill: bool,
    vertex: impl Fn(Pos2, Vec2, f32) -> Vertex,
) -> Mesh {
    const ARC: usize = 9;
    const SIDE: usize = 6;
    // for each corner the centre of its arc and the directions out of it, then points along the
    // side
    let inner = r.shrink(round);
    let middles = [inner.right_top(), inner.right_bottom(), inner.left_bottom(), inner.left_top()];
    let around: Vec<(Pos2, Vec2)> = (0..4)
        .flat_map(|i| {
            let out = move |k: f32| Vec2::angled((i as f32 - 1.0 + k) * FRAC_PI_2);
            let arc = (0..=ARC).map(move |k| (middles[i], out(k as f32 / ARC as f32)));
            let side =
                (1..SIDE).map(move |k| (middles[i].lerp(middles[(i + 1) % 4], k as f32 / SIDE as f32), out(1.0)));
            arc.chain(side)
        })
        .collect();
    let (first, n) = (m.vertices.len() as u32, around.len() as u32);
    for (ring, d) in depths.iter().enumerate() {
        m.vertices.extend(around.iter().map(|(c, out)| vertex(*c + *out * (round - d), *out, *d)));
        for i in (0..n).filter(|_| ring > 0) {
            let (b, next) = (first + ring as u32 * n, (i + 1) % n);
            m.add_triangle(b - n + i, b - n + next, b + i);
            m.add_triangle(b - n + next, b + next, b + i);
        }
    }
    let last = m.vertices.len() as u32 - n;
    for i in (2..n).filter(|_| fill) {
        m.add_triangle(last, last + i - 1, last + i);
    }
    m
}

/// Around what has the keyboard focus. Text fields do that themselves.
pub fn focus_ring(ctx: &egui::Context) {
    let Some(resp) = ctx.memory(|m| m.focused()).and_then(|id| ctx.read_response(id)) else { return };
    if resp.sense.senses_click() && !ctx.text_edit_focused() {
        let p = ctx.layer_painter(resp.layer_id).with_clip_rect(ctx.content_rect());
        let r = resp.rect.expand(2.0);
        let round = (r.height() / 2.0).min(12.0) as u8;
        p.rect_stroke(r, round, Stroke::new(2.0, TEXT), egui::StrokeKind::Outside);
    }
}
