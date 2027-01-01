//! The picture behind the top of artist and profile pages.

use crate::{
    art::art_uri,
    ui::{blur::blurred, prelude::*, surface::Backdrop},
};
use egui::{SizeHint, TextureHandle, TextureOptions, load::ImagePoll};

/// For going back and forth
const KEPT: usize = 6;

/// Blurred copies of a banner or photo
#[derive(Clone)]
pub struct Wash {
    light: TextureHandle,
    heavy: TextureHandle,
    /// 0 for most pictures, 1 for nearly white ones
    bright: f32,
}

impl App {
    /// Without a banner it's the colours of their photo. `t` is where the name starts, 0..1.
    pub(in crate::ui::pages) fn banner(
        &mut self,
        ui: &Ui,
        rect: Rect,
        t: f32,
        banner: Option<&str>,
        photo: Option<&str>,
    ) {
        match (banner, photo) {
            (Some(url), _) => self.sharp_banner(ui, rect, t, url),
            (None, Some(photo)) => self.photo_colours(ui, rect, photo),
            (None, None) => {}
        }
    }

    fn photo_colours(&mut self, ui: &Ui, rect: Rect, photo: &str) {
        let Some(Wash { heavy, bright, .. }) = self.wash(ui, photo, 48.0, [0.02, 0.16]) else { return };
        let p = ui.painter();
        strips(p, rect, heavy.id(), cover_uv(heavy.resolution_vec2(), rect), |_| 1.0);
        let least = egui::lerp(0.42..=0.80, bright);
        shade(p, rect, |y| egui::lerp(least..=1.0, smooth(y)));
    }

    /// Sharp at the top, more blurred and dimmer from `t` on, gone at the bottom
    fn sharp_banner(&mut self, ui: &Ui, rect: Rect, t: f32, url: &str) {
        let Some((sharp, shown)) = art_texture(ui, url, rect.width()) else { return };
        let soft = self.wash(ui, url, 256.0, [0.012, 0.05]);
        let bright = soft.as_ref().map_or(0.5, |w| w.bright);
        // faces are mostly in the upper half, so cut more from the bottom
        let crop = |size: Vec2| {
            let uv = cover_uv(size, rect);
            uv.translate(vec2(0.0, uv.top() * (0.35 / 0.5 - 1.0)))
        };
        // 0 to 1 between two heights
        let between = |from: f32, to: f32| move |y: f32| smooth((y - from) / (to - from).max(0.01));

        let p = ui.painter();
        strips(p, rect, sharp.id, crop(sharp.size), |_| shown);
        if let Some(Wash { light, heavy, .. }) = soft {
            let (some, most) = (between(t - 0.12, t + 0.12), between(t + 0.1, t + 0.4));
            strips(p, rect, light.id(), crop(light.resolution_vec2()), |y| some(y) * shown);
            strips(p, rect, heavy.id(), crop(heavy.resolution_vec2()), |y| most(y) * shown);
        }
        let (deep, gone) = (between(0.1, t + 0.2), between(t + 0.15, 1.0));
        let darkest = egui::lerp(0.62..=0.80, bright);
        shade(p, rect, |y| egui::lerp(egui::lerp(0.18..=darkest, deep(y))..=1.0, gone(y)));
        // darker behind the buttons at the top
        let top = Rect::from_min_size(rect.min, vec2(rect.width(), TOP_H + 60.0));
        let dark = Backdrop::Flat(Color32::from_black_alpha(egui::lerp(60.0..=150.0, bright) as u8));
        fade(p, top, dark, 1.0, false);
    }

    /// `px` is the width it's blurred at, `sigma` a fraction of that. None while the picture loads.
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

/// Fades to the page. `alpha` takes a height, 0..1.
fn shade(p: &Painter, rect: Rect, alpha: impl Fn(f32) -> f32) {
    let back = Backdrop::panel(p.ctx());
    strips_of(p, rect, back.texture(), alpha, |at, a| back.vertex(at, a));
}
