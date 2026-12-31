//! Covers and other pictures from the web, which load in the background and fade in.

use crate::{
    art::{art_uri, touch},
    ui::prelude::*,
};
use egui::load::{SizedTexture, TexturePoll};

/// Snap a rect to physical pixels so images are sampled 1:1.
fn snap(ui: &Ui, r: Rect) -> Rect {
    let ppp = ui.ctx().pixels_per_point();
    let f = |v: f32| (v * ppp).round() / ppp;
    Rect::from_min_max(pos2(f(r.min.x), f(r.min.y)), pos2(f(r.max.x), f(r.max.y)))
}

/// Texture for `url` scaled for drawing `points` wide, plus a 0..1 fade-in factor: art that
/// was still loading when first asked for fades in instead of popping.
pub fn art_texture(ui: &Ui, url: &str, points: f32) -> Option<(SizedTexture, f32)> {
    let ctx = ui.ctx();
    let uri = art_uri(url, points * ctx.pixels_per_point());
    touch(&uri);
    let key = Id::unique(("art-fade", &uri));
    match ctx.try_load_texture(&uri, egui::TextureOptions::LINEAR, egui::SizeHint::default()) {
        Ok(TexturePoll::Ready { texture }) => {
            let now = ctx.input(|i| i.time);
            let a = match ctx.data(|d| d.get_temp::<f64>(key)) {
                Some(t) if t < 0.0 => {
                    ctx.data_mut(|d| d.insert_temp(key, now));
                    0.0
                }
                Some(t) => ((now - t) / 0.2).clamp(0.0, 1.0) as f32,
                None => 1.0,
            };
            if a < 1.0 {
                ctx.request_repaint();
            }
            Some((texture, smooth(a)))
        }
        Ok(_) => {
            ctx.data_mut(|d| {
                if d.get_temp::<f64>(key).is_none() {
                    d.insert_temp(key, -1.0f64);
                }
            });
            None
        }
        Err(_) => None,
    }
}

/// Start loading art that's about to scroll into view.
pub fn prefetch(ui: &Ui, url: &str, points: f32) {
    let _ = art_texture(ui, url, points);
}

/// UV rect that crops a texture to fill `rect` (like CSS object-fit: cover).
pub fn cover_uv(size: Vec2, rect: Rect) -> Rect {
    let ta = size.x / size.y.max(1.0);
    let ra = rect.width() / rect.height().max(1.0);
    if ta > ra {
        let w = ra / ta;
        Rect::from_min_max(pos2((1.0 - w) / 2.0, 0.0), pos2((1.0 + w) / 2.0, 1.0))
    } else {
        let h = ta / ra;
        Rect::from_min_max(pos2(0.0, (1.0 - h) / 2.0), pos2(1.0, (1.0 + h) / 2.0))
    }
}

fn paint_texture(ui: &Ui, rect: Rect, tex: SizedTexture, r: u8, alpha: f32) {
    egui::Image::from_texture(tex)
        .corner_radius(r)
        .uv(cover_uv(tex.size, rect))
        .tint(Color32::from_white_alpha((alpha * 255.0).round() as u8))
        .paint_at(ui, rect);
}

/// Cover art with a placeholder underneath while it loads.
pub fn art(ui: &Ui, rect: Rect, url: Option<&str>, r: u8, glyph: &str) {
    art_for(ui, rect, url, r, glyph, rect.width());
}

/// Like `art`, for a rect that grows and shrinks: the picture is loaded once, for `points` wide.
pub fn art_for(ui: &Ui, rect: Rect, url: Option<&str>, r: u8, glyph: &str, points: f32) {
    if !ui.is_rect_visible(rect) {
        return;
    }
    let rect = if points == rect.width() { snap(ui, rect) } else { rect };
    let tex = url.and_then(|u| art_texture(ui, u, points));
    let alpha = tex.as_ref().map(|t| t.1).unwrap_or(0.0);
    if alpha < 1.0 {
        ui.painter().rect_filled(rect, r, tone().raised);
        if !glyph.is_empty() {
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                glyph,
                icon((rect.height() * 0.3).max(10.0)),
                tone().faint,
            );
        }
    }
    if let Some((t, a)) = tex {
        paint_texture(ui, rect, t, r, a);
    }
}

/// `art` that dissolves into the next picture when `url` changes.
pub fn art_dissolve(ui: &Ui, rect: Rect, url: Option<&str>, r: u8, glyph: &str, id: Id) {
    #[derive(Clone, Default)]
    struct Shown {
        url: Option<String>,
        before: Option<String>,
        at: f64,
    }
    let now = ui.input(|i| i.time);
    let mut s = ui.data(|d| d.get_temp::<Shown>(id)).unwrap_or_else(|| Shown {
        url: url.map(str::to_owned),
        at: -1.0,
        ..Default::default()
    });
    // The old one stays until the next has loaded.
    if s.url.as_deref() != url && url.is_none_or(|u| art_texture(ui, u, rect.width()).is_some()) {
        s = Shown { url: url.map(str::to_owned), before: s.url, at: now };
    }
    let t = ((now - s.at) / 0.22).clamp(0.0, 1.0) as f32;
    if t < 1.0 {
        art(ui, rect, s.before.as_deref(), r, glyph);
        if let Some((tex, a)) = s.url.as_deref().and_then(|u| art_texture(ui, u, rect.width())) {
            paint_texture(ui, snap(ui, rect), tex, r, a * smooth(t));
        }
        ui.ctx().request_repaint();
    } else {
        art(ui, rect, s.url.as_deref(), r, glyph);
    }
    ui.data_mut(|d| d.insert_temp(id, s));
}

/// Just the image, nothing while it loads.
pub fn art_image(ui: &Ui, rect: Rect, url: &str, r: u8) {
    let rect = snap(ui, rect);
    if let Some((t, a)) = art_texture(ui, url, rect.width()) {
        paint_texture(ui, rect, t, r, a);
    }
}

/// Paint a picture's part `uv` in horizontal strips whose opacity is `alpha(y)`, with `y` from 0 at the
/// top of `rect` to 1 at its bottom.
pub fn strips(p: &Painter, rect: Rect, tex: egui::TextureId, uv: Rect, alpha: impl Fn(f32) -> f32) {
    strips_of(p, rect, tex, alpha, |pos, a| {
        let uv = uv.lerp_inside((pos - rect.min) / rect.size());
        egui::epaint::Vertex { pos, uv, color: Color32::WHITE.gamma_multiply(a) }
    });
}

/// The same with any texture: `vertex` gives a corner of a strip, as strong as it's told.
pub fn strips_of(
    p: &Painter,
    rect: Rect,
    tex: egui::TextureId,
    alpha: impl Fn(f32) -> f32,
    vertex: impl Fn(Pos2, f32) -> egui::epaint::Vertex,
) {
    const N: u32 = 40;
    let mut m = egui::Mesh::with_texture(tex);
    for i in 0..=N {
        let t = i as f32 / N as f32;
        let (y, a) = (egui::lerp(rect.y_range(), t), alpha(t).clamp(0.0, 1.0));
        m.vertices.extend([rect.left(), rect.right()].map(|x| vertex(pos2(x, y), a)));
        if i > 0 {
            let n = i * 2;
            m.add_triangle(n - 2, n - 1, n);
            m.add_triangle(n - 1, n + 1, n);
        }
    }
    p.add(m);
}
