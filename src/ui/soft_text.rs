use super::blur::gaussian;
use eframe::egui::{
    self, Color32, ColorImage, Galley, Painter, Pos2, Rect, TextureHandle, TextureOptions, Vec2, pos2, vec2,
};

/// A line at a few strengths of blur, to fade between
pub struct SoftText {
    levels: Vec<TextureHandle>,
    /// Relative to the galley's origin, in points
    rect: Rect,
}

impl SoftText {
    /// As fractions of the text size
    const SIGMA: [f32; 3] = [0.04, 0.08, 0.125];
    pub const LEVELS: f32 = Self::SIGMA.len() as f32;

    /// `atlas` has to be taken after `g` was laid out. `g` can be larger than it's shown: `shrink`
    /// pixels become one.
    pub fn new(ctx: &egui::Context, g: &Galley, size: f32, shrink: usize, atlas: &ColorImage) -> Option<Self> {
        let ppp = g.pixels_per_point;
        let b = g.mesh_bounds;
        if !b.is_positive() {
            return None;
        }
        let n = shrink.max(1);
        let pad = (Self::SIGMA[2] * size * ppp * 3.0).ceil() / ppp;
        let origin = ((b.min - vec2(pad, pad)) * ppp).floor();
        let far = ((b.max + vec2(pad, pad)) * ppp).ceil();
        let part = |v: f32| (v / n as f32).ceil() as usize;
        let (w, h) = (part(far.x - origin.x), part(far.y - origin.y));
        if w > 4096 || h > 4096 {
            return None;
        }
        let full = glyphs(g, atlas, origin.to_vec2(), w * n, h * n);
        let mut small = shrunk(&full, n, w, h);
        let mut done = 0.0f32;
        let levels = Self::SIGMA.map(|s| {
            // it's already blurred, so only the difference
            let s = s * size * ppp / n as f32;
            gaussian(&mut small, w, h, 1, (s * s - done * done).max(0.0).sqrt());
            done = s;
            let px = small.iter().map(|v| Color32::from_white_alpha(v.round().clamp(0.0, 255.0) as u8)).collect();
            ctx.load_texture("soft-text", ColorImage::new([w, h], px), TextureOptions::LINEAR)
        });
        let shown = vec2((w * n) as f32, (h * n) as f32) / ppp;
        Some(SoftText { levels: levels.into(), rect: Rect::from_min_size(origin / ppp, shown) })
    }

    /// `level` is the blur, from 0 (use the sharp text then) to `LEVELS`.
    pub fn paint(&self, p: &Painter, origin: Pos2, scale: f32, level: f32, alpha: f32) {
        let r = Rect::from_min_size(origin + self.rect.min.to_vec2() * scale, self.rect.size() * scale);
        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        let level = level.clamp(0.0, Self::LEVELS);
        for (i, t) in self.levels.iter().enumerate() {
            let weight = 1.0 - (level - (i + 1) as f32).abs();
            let a = (alpha * weight * 255.0).round();
            if a >= 1.0 {
                p.image(t.id(), r, uv, Color32::from_white_alpha(a as u8));
            }
        }
    }
}

/// Copies the letters out of the atlas. `origin` is the top left pixel.
fn glyphs(g: &Galley, atlas: &ColorImage, origin: Vec2, w: usize, h: usize) -> Vec<u8> {
    let mut out = vec![0u8; w * h];
    for row in &g.rows {
        for glyph in row.glyphs.iter().filter(|g| !g.uv_rect.is_nothing()) {
            let Some(v) = row.visuals.mesh.vertices.get(glyph.first_vertex as usize) else { continue };
            let at = ((row.pos + v.pos.to_vec2()) * g.pixels_per_point - origin).round();
            let (min, max) = (glyph.uv_rect.min, glyph.uv_rect.max);
            for y in min[1]..max[1] {
                for x in min[0]..max[0] {
                    let (dx, dy) = (at.x as isize + (x - min[0]) as isize, at.y as isize + (y - min[1]) as isize);
                    if dx < 0 || dy < 0 || dx >= w as isize || dy >= h as isize {
                        continue;
                    }
                    let a = atlas.pixels()[y as usize * atlas.width() + x as usize].a();
                    // joined letters overlap, don't add them up
                    let to = &mut out[dy as usize * w + dx as usize];
                    *to = (*to).max(a);
                }
            }
        }
    }
    out
}

/// `n` times smaller, by averaging
fn shrunk(px: &[u8], n: usize, w: usize, h: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; w * h];
    for (y, row) in px.chunks_exact(w * n).enumerate() {
        for (x, v) in row.iter().enumerate() {
            out[y / n * w + x / n] += *v as f32 / (n * n) as f32;
        }
    }
    out
}
