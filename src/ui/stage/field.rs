//! What's behind the full-screen player: soft blobs of the cover's colours, drifting slowly.

use crate::{
    art::art_uri,
    ui::{
        palette::{DEFAULT_PALETTE, Palette, palette_of},
        prelude::*,
    },
};
use egui::{SizeHint, load::ImagePoll};

/// The colours of the cover that's on, fading over from those of the one before.
pub struct Wash {
    /// The cover's address, and its colours.
    now: Option<(String, Palette)>,
    before: Palette,
    changed_at: f64,
}

impl Default for Wash {
    fn default() -> Self {
        Wash { now: None, before: DEFAULT_PALETTE, changed_at: -10.0 }
    }
}

impl Wash {
    /// Go over to the colours of another cover, once it's loaded.
    pub fn follow(&mut self, ctx: &egui::Context, cover: Option<String>, now: f64) {
        let Some(url) = cover.filter(|url| self.now.as_ref().is_none_or(|(u, _)| u != url)) else { return };
        let Ok(ImagePoll::Ready { image }) = ctx.try_load_image(&art_uri(&url, 48.0), SizeHint::default()) else {
            return;
        };
        self.turn_to(url, palette_of(&image), now);
    }

    /// Go over to the colours of a theme.
    pub fn stay(&mut self, theme: Palette, now: f64) {
        if self.now.as_ref().is_none_or(|(_, p)| *p != theme) {
            self.turn_to(String::new(), theme, now);
        }
    }

    fn turn_to(&mut self, url: String, colours: Palette, now: f64) {
        // In the middle of a change, the newer colours count once it's past half.
        if let Some((_, p)) = self.now.as_ref().filter(|_| now - self.changed_at > 0.8) {
            self.before = *p;
        }
        self.changed_at = now;
        self.now = Some((url, colours));
    }

    /// The field over `full` at this moment. It keeps the window drawing: it's always moving.
    pub fn field(&self, ctx: &egui::Context, full: Rect, now: f64) -> Field {
        let mix = (((now - self.changed_at) / 1.6).clamp(0.0, 1.0)) as f32;
        if mix < 1.0 {
            ctx.request_repaint();
        } else {
            ctx.request_repaint_after(Duration::from_millis(33));
        }
        let to = self.now.as_ref().map_or(DEFAULT_PALETTE, |(_, p)| *p);
        Field { from: self.before, to, mix, t: now as f32, full }
    }
}

/// Blobs of a cover's colours at one moment, darkened so white text reads on them. The colours come
/// from one function, so text can be mixed with them.
#[derive(Clone, Copy)]
pub struct Field {
    from: Palette,
    to: Palette,
    /// How far it has faded from `from` to `to`, 0..1.
    mix: f32,
    t: f32,
    full: Rect,
}

impl Field {
    /// Its colour at a point.
    pub fn at(&self, p: Pos2) -> Color32 {
        let x = (p.x - self.full.left()) / self.full.width().max(1.0);
        let y = (p.y - self.full.top()) / self.full.height().max(1.0);
        let aspect = self.full.width() / self.full.height().max(1.0);
        let a = blobs(&self.from, x, y, aspect, self.t);
        let b = blobs(&self.to, x, y, aspect, self.t);
        let m = smooth(self.mix);
        let [r, g, b] = [0, 1, 2].map(|i| ((a[i] + (b[i] - a[i]) * m).clamp(0.0, 1.0) * 255.0).round() as u8);
        Color32::from_rgb(r, g, b)
    }

    /// Paints it as a grid with coloured corners: smooth at any size, cheap to redraw.
    pub fn paint(&self, p: &Painter) {
        let (nx, ny) = (36u32, 24u32);
        let mut mesh = egui::Mesh::default();
        for j in 0..=ny {
            for i in 0..=nx {
                let at = pos2(
                    self.full.left() + self.full.width() * i as f32 / nx as f32,
                    self.full.top() + self.full.height() * j as f32 / ny as f32,
                );
                mesh.colored_vertex(at, self.at(at));
            }
        }
        for j in 0..ny {
            for i in 0..nx {
                let a = j * (nx + 1) + i;
                mesh.add_triangle(a, a + 1, a + nx + 2);
                mesh.add_triangle(a, a + nx + 2, a + nx + 1);
            }
        }
        p.add(mesh);
    }
}

/// The colour at a point (0..1) at time `t`, as red, green and blue.
fn blobs(pal: &Palette, x: f32, y: f32, aspect: f32, t: f32) -> [f32; 3] {
    // Each blob wanders on its own slow loop.
    const PATHS: [(f32, f32, f32, f32); 4] =
        [(0.13, 0.10, 0.0, 1.3), (0.11, 0.15, 2.1, 0.4), (0.09, 0.12, 4.2, 3.3), (0.15, 0.08, 5.4, 2.2)];
    // They glow over a dark tint of the cover; where none reach, the tint shows.
    let base = pal[0].map(|v| v * 0.12);
    let mut acc = [0.0f32; 3];
    let mut wsum = 0.0;
    for (i, (sx, sy, px, py)) in PATHS.iter().enumerate() {
        let cx = 0.5 + 0.45 * (t * sx + px).sin();
        let cy = 0.5 + 0.45 * (t * sy + py).cos();
        let r = if i == 0 { 0.50 } else { 0.40 };
        let d = ((x - cx) * aspect).powi(2) + (y - cy).powi(2);
        let w = (-d / (r * r)).exp();
        for c in 0..3 {
            acc[c] += pal[i][c] * w;
        }
        wsum += w;
    }
    let cover = wsum.min(1.0);
    let norm = wsum.max(1.0);
    // Darker towards the edges and overall, so white text stays readable.
    let v = 1.0 - 0.5 * ((x - 0.5).powi(2) + (y - 0.5).powi(2)) * 2.0;
    [0, 1, 2].map(|c| (base[c] * (1.0 - cover) + acc[c] / norm * 0.55) * v)
}
