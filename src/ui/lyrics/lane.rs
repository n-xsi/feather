//! One voice of a line: its layout, and painting it with the sung part lit.

use super::sweep::{SOFT, Sweep, WAVE};
use crate::{
    spotify::{Lane, Word},
    ui::{bidi, prelude::*},
};
use egui::{Mesh, epaint::Vertex};

pub fn lane_galley(ui: &Ui, text: &str, font: &FontId, w: f32, right: bool) -> Arc<Galley> {
    let col = Color32::PLACEHOLDER;
    let mut job = if bidi::has_rtl(text) {
        // wrap in reading order, lay out in drawing order
        let mut job = LayoutJob::default();
        for (i, row) in rtl_rows(ui, text, font, w, 8).iter().enumerate() {
            if i > 0 {
                job.append("\n", 0.0, egui::TextFormat::simple(font.clone(), col));
            }
            bidi::push(&mut job, row, font.clone(), col);
        }
        job
    } else {
        LayoutJob::simple(text.to_owned(), font.clone(), col, w)
    };
    if right {
        job.halign = egui::Align::RIGHT;
    }
    ui.painter().layout_job(job)
}

#[derive(Clone, Copy)]
pub struct Light {
    pub dim: Color32,
    pub lit: Color32,
    /// 0 is all dim, 1 has the sung part fully lit
    pub act: f32,
    /// Song position in ms
    pub pos: f64,
}

/// Scaled about `origin`. Sung text rises a little. `em` is the size it was laid out at.
pub fn paint_lane(ui: &Ui, g: &Galley, lane: &Lane, origin: Pos2, scale: f32, em: f32, light: Light) {
    let atlas = ui.fonts(|f| f.font_image_resolution());
    let norm = vec2(1.0 / atlas[0] as f32, 1.0 / atlas[1] as f32);
    let rtl = bidi::has_rtl(&lane.text);
    let words = Places::of(g, lane, rtl);
    let front = (!lane.words.is_empty()).then(|| Front::new(lane, &words.ends, em, light));

    let mut m = Mesh::with_texture(egui::TextureId::default());
    // of the rows above
    let (mut n, mut before) = (0, 0.0);
    for row in &g.rows {
        let verts = &row.visuals.mesh.vertices;
        for (j, glyph) in row.glyphs.iter().enumerate() {
            let Some(quad) = verts.get(glyph.first_vertex as usize..glyph.first_vertex as usize + 4) else { continue };
            if glyph.uv_rect.is_nothing() {
                continue;
            }
            let (word, start) = words.glyphs.get(n + j).map_or((None, f32::MAX), |p| (Some(p.0), p.1));
            let glow = |x: f32| {
                let along = if rtl { before + row.rect().width() - x } else { start + x - glyph.pos.x };
                front.as_ref().map_or((1.0, 0.0), |f| (f.lit(along, word), f.rise(along)))
            };
            let slices = if front.is_some() && light.act > 0.0 { em * 0.1 } else { f32::INFINITY };
            add_glyph(&mut m, quad, slices, |x, y, uv| {
                let (glow, up) = glow(x);
                let mut color = lerp_premul(light.dim, light.lit, glow * light.act);
                if glyph.is_color {
                    color = Color32::from_white_alpha(color.a());
                }
                let pos = origin + (row.pos.to_vec2() + vec2(x, y - up)) * scale;
                Vertex { pos, uv: pos2(uv.x * norm.x, uv.y * norm.y), color }
            });
        }
        n += row.glyphs.len();
        before += row.rect().width();
    }
    ui.painter().add(m);
}

/// Cuts a glyph into slices about `w` wide. Colour and height are linear between vertices, so only
/// thin slices follow the curves. `corner` gets the place of a corner and its place in the texture.
fn add_glyph(m: &mut Mesh, quad: &[Vertex], w: f32, corner: impl Fn(f32, f32, Pos2) -> Vertex) {
    let (left, right) = (quad[0], quad[3]);
    let wide = right.pos.x - left.pos.x;
    let slices = (wide / w).ceil().clamp(1.0, 24.0) as u32;
    let base = m.vertices.len() as u32;
    for i in 0..=slices {
        let t = i as f32 / slices as f32;
        let x = left.pos.x + wide * t;
        let u = egui::lerp(left.uv.x..=right.uv.x, t);
        m.vertices.push(corner(x, left.pos.y, pos2(u, left.uv.y)));
        m.vertices.push(corner(x, right.pos.y, pos2(u, right.uv.y)));
        if i > 0 {
            let k = base + i * 2;
            m.indices.extend([k - 2, k - 1, k, k - 1, k + 1, k]);
        }
    }
}

/// Of words along a lane, in points
struct Places {
    ends: Vec<f32>,
    /// Word and start of each glyph, one per character. In right-to-left rows we don't know which
    /// glyph belongs to which word, so those fill from the right by the length of the words.
    glyphs: Vec<(usize, f32)>,
}

impl Places {
    fn of(g: &Galley, lane: &Lane, rtl: bool) -> Self {
        let chars = |w: &Word| w.text.chars().count();
        let mut out = Places { ends: Vec::with_capacity(lane.words.len()), glyphs: Vec::new() };
        if rtl {
            let all: f32 = g.rows.iter().map(|r| r.rect().width()).sum();
            let total = lane.words.iter().map(chars).sum::<usize>().max(1) as f32;
            let mut n = 0;
            for w in &lane.words {
                n += chars(w);
                out.ends.push(all * n as f32 / total);
            }
            return out;
        }
        let mut x = 0.0;
        let mut glyphs = g.rows.iter().flat_map(|r| &r.glyphs);
        for (k, w) in lane.words.iter().enumerate() {
            for glyph in glyphs.by_ref().take(chars(w)) {
                out.glyphs.push((k, x));
                x += glyph.advance_width;
            }
            out.ends.push(x);
        }
        out
    }
}

struct Front<'a> {
    words: &'a [Word],
    x: f32,
    em: f32,
    light: Light,
}

impl<'a> Front<'a> {
    fn new(lane: &'a Lane, ends: &[f32], em: f32, light: Light) -> Self {
        let first = lane.words.first().map_or(0, |w| w.start);
        let x = Sweep::new(&lane.words, ends, em).glide((light.pos - first as f64) as f32);
        Front { words: &lane.words, x, em, light }
    }

    /// In a pause the light waits between two words: the one before is fully lit, the one after
    /// stays dark.
    fn lit(&self, x: f32, word: Option<usize>) -> f32 {
        let by_place = smooth((self.x - x) / (self.em * SOFT) + 0.5);
        let Some(w) = word.map(|k| &self.words[k]) else { return by_place };
        let since = |t: u64| (self.light.pos - t as f64) as f32;
        by_place.max(smooth(since(w.end) / 260.0)) * smooth((since(w.start) + 260.0) / 260.0)
    }

    /// In points
    fn rise(&self, x: f32) -> f32 {
        smooth((self.x - x) / (self.em * WAVE) + 0.15) * self.em * 0.06 * self.light.act
    }
}

fn lerp_premul(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}
