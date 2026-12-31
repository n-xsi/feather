//! The interface's colours, worked out from the cover that's playing.
//!
//! Only the hue and strength of a cover's colours are used, never their lightness: that is fixed
//! for each surface and text, so everything stays as readable over a yellow cover as over a black
//! one. The maths is done in OKLab, where equal steps look equal whatever the hue.

use super::{
    motion::smooth,
    oklab::{oklab, paint},
    palette::{Palette, palette_of},
    theme::Tones,
};
use crate::art::art_uri;
use eframe::egui::{self, SizeHint, load::ImagePoll};

/// Two colours of a cover without their lightness (OKLab's a and b). Zero is grey.
#[derive(Clone, Copy, Debug, Default)]
struct Seed {
    main: [f32; 2],
    other: [f32; 2],
}

impl Seed {
    fn of(pal: &Palette) -> Self {
        let ab = |c: [f32; 3]| {
            let [_, a, b] = oklab(c);
            [a, b]
        };
        Seed { main: ab(pal[0]), other: ab(pal[1]) }
    }

    /// Part of the way to another one. Opposite hues meet in grey rather than passing through
    /// every hue between them.
    fn mix(self, to: Seed, t: f32) -> Seed {
        let m = |a: [f32; 2], b: [f32; 2]| [egui::lerp(a[0]..=b[0], t), egui::lerp(a[1]..=b[1], t)];
        Seed { main: m(self.main, to.main), other: m(self.other, to.other) }
    }

    fn tones(self) -> Tones {
        // How colourful the cover is: grey ones leave the window grey, but it doesn't take much.
        let vivid = |c: [f32; 2]| ((c[0].hypot(c[1]) - 0.006) / 0.04).clamp(0.0, 1.0);
        let (k, k2) = (vivid(self.main), vivid(self.other));
        let on = |l: f32, chroma: f32| paint(l, self.main, chroma * k);
        Tones {
            frame: [on(0.200, 0.030), paint(0.172, self.other, 0.026 * k2)],
            page: on(0.240, 0.018),
            hover: on(0.275, 0.020),
            raised: on(0.302, 0.021),
            lifted: on(0.347, 0.023),
            line: on(0.314, 0.019),
            dim: on(0.745, 0.018),
            faint: on(0.645, 0.018),
            live: on(egui::lerp(0.93..=0.80, k), 0.115),
            stage: false,
        }
    }
}

/// Follows the music: the colours fade over when a song with another cover starts.
#[derive(Default)]
pub struct Tint {
    /// The cover the colours come from.
    url: Option<String>,
    from: Seed,
    to: Seed,
    at: f64,
}

impl Tint {
    const FADE: f64 = 0.8;

    fn at(&self, now: f64) -> (Seed, bool) {
        let t = (now - self.at) / Self::FADE;
        if t >= 1.0 { (self.to, false) } else { (self.from.mix(self.to, smooth(t as f32)), true) }
    }

    /// The colours for this frame. `url` is the cover to follow; none means grey.
    pub fn follow(&mut self, ctx: &egui::Context, url: Option<&str>) -> Tones {
        let now = ctx.input(|i| i.time);
        if self.url.as_deref() != url {
            // Until the cover has loaded, the colours stay as they are.
            let next = match url {
                None => Some(Seed::default()),
                Some(u) => match ctx.try_load_image(&art_uri(u, 48.0), SizeHint::default()) {
                    Ok(ImagePoll::Ready { image }) => Some(Seed::of(&palette_of(&image))),
                    Ok(_) => None,
                    Err(_) => Some(Seed::default()),
                },
            };
            if let Some(next) = next {
                self.from = self.at(now).0;
                self.to = next;
                self.at = now;
                self.url = url.map(str::to_owned);
            }
        }
        let (seed, moving) = self.at(now);
        if moving {
            ctx.request_repaint();
        }
        seed.tones()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::{DANGER, INK, TEXT};
    use eframe::egui::Color32;

    fn luminance(c: Color32) -> f32 {
        let f = |v: u8| {
            let v = v as f32 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
    }

    /// WCAG contrast, 1 to 21.
    fn contrast(a: Color32, b: Color32) -> f32 {
        let (a, b) = (luminance(a), luminance(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    /// Covers of every hue, from grey to as colourful as they get.
    fn seeds() -> impl Iterator<Item = Seed> {
        (0..72).flat_map(|h| {
            let a = (h as f32 * 5.0).to_radians();
            [0.0, 0.03, 0.09, 0.3]
                .map(|c| Seed { main: [a.cos() * c, a.sin() * c], other: [-a.sin() * c, a.cos() * c] })
        })
    }

    #[test]
    fn text_is_readable_over_every_cover() {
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
    fn surfaces_step_up_from_the_frame() {
        for s in seeds() {
            let t = s.tones();
            let steps = [t.frame[1], t.frame[0], t.page, t.hover, t.raised, t.lifted].map(luminance);
            assert!(steps.is_sorted(), "{steps:?} for {s:?}");
        }
    }

    #[test]
    fn grey_covers_leave_the_window_grey() {
        let t = Seed::of(&[[0.4; 3], [0.2; 3], [0.6; 3], [0.1; 3]]).tones();
        for c in [t.page, t.raised, t.dim, t.live, t.frame[0]] {
            let (hi, lo) = (c.r().max(c.g()).max(c.b()), c.r().min(c.g()).min(c.b()));
            assert!(hi - lo <= 1, "{c:?}");
        }
    }
}
