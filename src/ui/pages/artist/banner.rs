//! The picture behind the top of the artist page, which melts into it.

use crate::{
    art::art_uri,
    ui::{blur::blurred, prelude::*},
};
use egui::{SizeHint, TextureHandle, TextureId, TextureOptions, load::ImagePoll};

/// How many artists' blurred pictures are kept, for going back and forth between them.
const KEPT: usize = 6;

/// Blurred copies of an artist's banner or photo.
#[derive(Clone)]
pub struct Wash {
    light: TextureHandle,
    heavy: TextureHandle,
    /// How bright the picture is as a whole: 0 for most, 1 for ones that are nearly white.
    bright: f32,
}

impl App {
    /// Paint an artist's banner in `rect`, or without one, the colours of their photo. `t` is where
    /// their name starts, 0..1 down the rect.
    pub(super) fn banner(&mut self, ui: &Ui, rect: Rect, t: f32, banner: Option<&str>, photo: Option<&str>) {
        match (banner, photo) {
            (Some(url), _) => self.sharp_banner(ui, rect, t, url),
            (None, Some(photo)) => self.photo_colours(ui, rect, photo),
            (None, None) => {}
        }
    }

    fn photo_colours(&mut self, ui: &Ui, rect: Rect, photo: &str) {
        let Some(Wash { heavy, bright, .. }) = self.wash(ui, photo, 48.0, [0.02, 0.16]) else { return };
        let p = ui.painter();
        strips(p, rect, heavy.id(), cover_uv(heavy.resolution_vec2(), rect), Color32::WHITE, |_| 1.0);
        let least = egui::lerp(0.42..=0.80, bright);
        shade(p, rect, |y| egui::lerp(least..=1.0, smooth(y)));
    }

    /// Sharp at the top, then more and more blurred and dimmed from `t`, and gone at the bottom.
    fn sharp_banner(&mut self, ui: &Ui, rect: Rect, t: f32, url: &str) {
        let Some((sharp, shown)) = art_texture(ui, url, rect.width()) else { return };
        let soft = self.wash(ui, url, 256.0, [0.012, 0.05]);
        let bright = soft.as_ref().map_or(0.5, |w| w.bright);
        // Faces are mostly in the upper half: keep more of the top than of the bottom.
        let crop = |size: Vec2| {
            let uv = cover_uv(size, rect);
            uv.translate(vec2(0.0, uv.top() * (0.35 / 0.5 - 1.0)))
        };
        // From 0 to 1 between two heights.
        let between = |from: f32, to: f32| move |y: f32| smooth((y - from) / (to - from).max(0.01));

        let p = ui.painter();
        strips(p, rect, sharp.id, crop(sharp.size), Color32::WHITE, |_| shown);
        if let Some(Wash { light, heavy, .. }) = soft {
            let (some, most) = (between(t - 0.12, t + 0.12), between(t + 0.1, t + 0.4));
            strips(p, rect, light.id(), crop(light.resolution_vec2()), Color32::WHITE, |y| some(y) * shown);
            strips(p, rect, heavy.id(), crop(heavy.resolution_vec2()), Color32::WHITE, |y| most(y) * shown);
        }
        let (deep, gone) = (between(0.1, t + 0.2), between(t + 0.15, 1.0));
        let darkest = egui::lerp(0.62..=0.80, bright);
        shade(p, rect, |y| egui::lerp(egui::lerp(0.18..=darkest, deep(y))..=1.0, gone(y)));
        // The buttons at the top need some dark behind them.
        let top = Rect::from_min_size(rect.min, vec2(rect.width(), TOP_H + 60.0));
        fade(p, top, Color32::from_black_alpha(egui::lerp(60.0..=150.0, bright) as u8), false);
    }

    /// Two blurred copies of a picture, made from a version `px` wide. `sigma` is how blurred each
    /// is, as a fraction of its width. `None` while the picture loads.
    fn wash(&mut self, ui: &Ui, url: &str, px: f32, sigma: [f32; 2]) -> Option<Wash> {
        let washes = &mut self.artists.washes;
        if let Some((_, w)) = washes.iter().find(|(u, _)| u == url) {
            return Some(w.clone());
        }
        let Ok(ImagePoll::Ready { image }) = ui.ctx().try_load_image(&art_uri(url, px), SizeHint::default()) else {
            return None;
        };
        let [light, heavy] = sigma.map(|s| ui.ctx().load_texture("wash", blurred(&image, s), TextureOptions::LINEAR));
        let sum: f32 = image.pixels().iter().map(|c| c.intensity()).sum();
        let bright = smooth((sum / image.pixels().len().max(1) as f32 - 0.30) / 0.45);
        let wash = Wash { light, heavy, bright };
        if washes.len() >= KEPT {
            washes.remove(0);
        }
        washes.push((url.to_owned(), wash.clone()));
        Some(wash)
    }
}

/// Covers `rect` with the page's colour, as strongly as `alpha` says for each height (0..1).
fn shade(p: &Painter, rect: Rect, alpha: impl Fn(f32) -> f32) {
    let white = Rect::from_min_max(egui::epaint::WHITE_UV, egui::epaint::WHITE_UV);
    strips(p, rect, TextureId::default(), white, tone().page, alpha);
}
