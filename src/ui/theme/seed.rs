//! All colours come from a few numbers, of a cover or a theme.
//!
//! Only hue and strength are free, and the lightness of the surfaces within limits. The rest is
//! fixed, so text is as readable with a yellow cover as with a black one.

use super::Tones;
use crate::ui::{
    oklab::{oklab, paint},
    palette::Palette,
};
use eframe::egui::{self, Color32};

/// Hues are directions in OKLab (a, b) and their length is the strength: 1 for a colourful cover, 0
/// for grey.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Seed {
    /// Surfaces, and the window's far corner
    pub main: [f32; 2],
    pub other: [f32; 2],
    /// What's playing
    pub live: [f32; 2],
    /// Added to the lightness of the surfaces
    pub level: f32,
}

impl Seed {
    /// Hints aren't readable on anything lighter.
    pub const BRIGHTEST: f32 = 0.035;

    pub fn of(pal: &Palette) -> Self {
        let hue = |c: [f32; 3]| {
            let [_, a, b] = oklab(c);
            let len = a.hypot(b);
            // grey covers leave the window grey, but a little colour is enough
            let k = ((len - 0.006) / 0.04).clamp(0.0, 1.0) / len.max(1e-6);
            [a * k, b * k]
        };
        Seed { main: hue(pal[0]), other: hue(pal[1]), live: hue(pal[0]), level: 0.0 }
    }

    /// Opposite hues go through grey, not through all the hues in between.
    pub fn mix(self, to: Seed, t: f32) -> Seed {
        let one = |a: f32, b: f32| egui::lerp(a..=b, t);
        let two = |a: [f32; 2], b: [f32; 2]| [one(a[0], b[0]), one(a[1], b[1])];
        Seed {
            main: two(self.main, to.main),
            other: two(self.other, to.other),
            live: two(self.live, to.live),
            level: one(self.level, to.level),
        }
    }

    /// For full screen, like from a cover
    pub fn palette(self) -> Palette {
        let strength = |hue: [f32; 2]| hue[0].hypot(hue[1]).min(1.3);
        [(0.50, self.main, 0.110), (0.34, self.other, 0.070), (0.46, self.live, 0.090), (0.24, self.main, 0.045)].map(
            |(l, hue, chroma)| {
                let [r, g, b, _] = paint(l, hue, chroma * strength(hue)).to_normalized_gamma_f32();
                [r, g, b]
            },
        )
    }

    pub fn tones(self) -> Tones {
        let strength = |hue: [f32; 2]| hue[0].hypot(hue[1]);
        let on = |l: f32, chroma: f32| paint((l + self.level).max(0.0), self.main, chroma * strength(self.main));
        // lighter text on lighter surfaces
        let text = |l: f32| paint(l + self.level.max(0.0), self.main, 0.018 * strength(self.main).min(1.0));
        let k = strength(self.live);
        let far = paint((0.172 + self.level).max(0.0), self.other, 0.026 * strength(self.other));
        let (page, raised, lifted) = (on(0.240, 0.018), on(0.302, 0.021), on(0.347, 0.023));
        Tones {
            frame: [on(0.200, 0.030), far],
            page,
            card: page,
            hover: on(0.275, 0.020),
            raised,
            lifted,
            menu: raised,
            menu_hot: lifted,
            line: on(0.314, 0.019),
            dim: text(0.745),
            faint: text(0.645),
            live: paint(egui::lerp(0.93..=0.80, k.min(1.0)), self.live, 0.115 * k),
            stage: false,
        }
    }

    /// Surfaces are see-through on glass. Text is lighter, because glass can be lighter too.
    pub fn on_glass(self) -> Tones {
        let t = self.tones();
        let white = Color32::from_white_alpha;
        let text = |l: f32| paint(l, self.main, 0.022 * self.main[0].hypot(self.main[1]).min(1.0));
        let live = self.live[0].hypot(self.live[1]);
        Tones {
            card: white(14),
            hover: white(14),
            raised: white(22),
            lifted: white(31),
            line: white(22),
            dim: text(0.825),
            faint: text(0.75),
            live: paint(egui::lerp(0.94..=0.84, live.min(1.0)), self.live, 0.115 * live),
            ..t
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::ui::theme::{DANGER, INK, TEXT};

    pub fn luminance(c: Color32) -> f32 {
        let f = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    }

    /// WCAG contrast, 1 to 21.
    pub fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Every hue, grey to very strong, dark to light
    pub fn seeds() -> impl Iterator<Item = Seed> {
        (0..72).flat_map(|h| {
            let hue = move |by: f32, k: f32| {
                let a = (h as f32 * 5.0 + by).to_radians();
                [a.cos() * k, a.sin() * k]
            };
            [0.0, 0.5, 1.0, 2.0].into_iter().flat_map(move |k| {
                [-0.15, -0.06, 0.0, Seed::BRIGHTEST].map(|level| Seed {
                    main: hue(0.0, k),
                    other: hue(90.0, k),
                    live: hue(180.0, k.min(1.2)),
                    level,
                })
            })
        })
    }

    #[test]
    fn text_contrast() {
        for s in seeds() {
            let t = s.tones();
            for (what, ink, on, least) in [
                ("text on a pressed field", TEXT, t.lifted, 7.0),
                ("second lines", t.dim, t.page, 4.5),
                ("second lines under the pointer", t.dim, t.hover, 4.5),
                ("second lines on a field", t.dim, t.raised, 4.5),
                ("second lines on the frame", t.dim, t.frame[0], 4.5),
                ("hints", t.faint, t.page, 4.5),
                ("hints on the frame", t.faint, t.frame[0], 4.5),
                ("what's playing", t.live, t.page, 4.5),
                ("what's playing, on a field", t.live, t.raised, 4.5),
                ("errors", DANGER, t.page, 4.5),
                ("a light button", INK, TEXT, 7.0),
            ] {
                let c = contrast(ink, on);
                assert!(c >= least, "{what}: {c:.2} for {s:?}");
            }
        }
    }

    #[test]
    fn surface_order() {
        for s in seeds() {
            let t = s.tones();
            let steps = [t.frame[1], t.frame[0], t.page, t.hover, t.raised, t.lifted].map(luminance);
            assert!(steps.is_sorted(), "{steps:?} for {s:?}");
        }
    }

    #[test]
    fn grey_cover() {
        let t = Seed::of(&[[0.4; 3], [0.2; 3], [0.6; 3], [0.1; 3]]).tones();
        for c in [t.page, t.raised, t.dim, t.live, t.frame[0]] {
            let (hi, lo) = (c.r().max(c.g()).max(c.b()), c.r().min(c.g()).min(c.b()));
            assert!(hi - lo <= 1, "{c:?}");
        }
    }
}
