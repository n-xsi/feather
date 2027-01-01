use crate::ui::{
    blur::gaussian,
    motion::{lerp_color, smooth},
    oklab::{oklab, srgb},
    theme::Seed,
};
use eframe::egui::{Color32, ColorImage, Pos2, lerp};

const W: usize = 96;
const H: usize = 60;

/// Lightness in OKLab, darkest to lightest. First between the panels, then through one, which has
/// to be dark enough for text.
const OPEN: [f32; 2] = [0.140, 0.360];
const GLASS: [f32; 2] = [0.150, 0.308];

/// How much white is mixed in
const MILK: f32 = 0.08;

/// Colours this dark have so few levels that they show bands. So the pictures are brighter and get
/// dimmed when they're drawn.
pub const GAIN: f32 = 2.0;

#[derive(Clone, PartialEq)]
pub struct Pictures {
    /// Between the panels
    pub open: ColorImage,
    /// Seen through a panel
    pub glass: ColorImage,
}

impl Pictures {
    /// Stretched over the window
    pub fn of_cover(cover: &ColorImage) -> Self {
        let [w, h] = cover.resolution();
        Self::of(|x, y| {
            let at = |v: f32, n: usize| ((v * n as f32) as usize).min(n.saturating_sub(1));
            let c = cover.pixels().get(at(y, h) * w + at(x, w)).copied().unwrap_or_default();
            oklab([c.r(), c.g(), c.b()].map(|v| v as f32 / 255.0))
        })
    }

    /// A few lights in the theme's colours
    pub fn of_colours(s: Seed) -> Self {
        // colour, centre (0..1), reach, lightness
        let lights = [
            (s.main, [0.10, 0.02], 0.62, 0.66),
            (s.other, [0.98, 0.92], 0.56, 0.56),
            (s.live, [0.78, 0.04], 0.34, 0.68),
            (s.main, [0.30, 1.04], 0.36, 0.46),
        ];
        Self::of(|x, y| {
            let mut sum = [0.16 * 0.45, 0.0, 0.0];
            let mut total = 0.45;
            for (hue, [cx, cy], reach, l) in lights {
                let d = ((x - cx) * 1.6).powi(2) + (y - cy).powi(2);
                let w = (-d / (reach * reach)).exp();
                let strong = 0.11 * hue[0].hypot(hue[1]).min(1.4) / hue[0].hypot(hue[1]).max(1e-6);
                for (sum, v) in sum.iter_mut().zip([l + s.level, hue[0] * strong, hue[1] * strong]) {
                    *sum += v * w;
                }
                total += w;
            }
            sum.map(|v| v / total)
        })
    }

    /// `color` takes a point (0..1) and returns OKLab.
    fn of(color: impl Fn(f32, f32) -> [f32; 3]) -> Self {
        let mid = |i: usize, n: usize| (i as f32 + 0.5) / n as f32;
        let mut px: Vec<f32> = (0..W * H).flat_map(|i| color(mid(i % W, W), mid(i / W, H))).collect();
        gaussian(&mut px, W, H, 3, 0.07 * W as f32);
        spread(&mut px);
        let open = picture(&px, OPEN, [1.25, 0.11], 0.0);
        gaussian(&mut px, W, H, 3, 0.08 * W as f32);
        let glass = picture(&px, GLASS, [1.35, 0.10], MILK);
        Pictures { open, glass }
    }

    /// Through a panel, at 0..1
    pub fn seen(&self, at: Pos2) -> Color32 {
        let px = self.glass.pixels();
        let split = |v: f32, n: usize| {
            let v = (v * n as f32 - 0.5).clamp(0.0, n as f32 - 1.0);
            (v as usize, (v as usize + 1).min(n - 1), v.fract())
        };
        let ((x0, x1, tx), (y0, y1, ty)) = (split(at.x, W), split(at.y, H));
        let row = |y: usize| lerp_color(px[y * W + x0], px[y * W + x1], tx);
        let c = lerp_color(row(y0), row(y1), ty);
        dimmed([c.r(), c.g(), c.b()].map(f32::from))
    }

    /// Average of `glass`
    pub fn mean(&self) -> Color32 {
        let px = self.glass.pixels();
        let sum = |part: fn(&Color32) -> u8| px.iter().map(|c| part(c) as f32).sum::<f32>() / px.len() as f32;
        dimmed([sum(Color32::r), sum(Color32::g), sum(Color32::b)])
    }
}

/// As it's drawn, without `GAIN`
fn dimmed(c: [f32; 3]) -> Color32 {
    let [r, g, b] = c.map(|v| (v / GAIN).round() as u8);
    Color32::from_rgb(r, g, b)
}

/// Lightness to 0..1. Half is the value and half is its rank, so every cover has light and dark
/// parts.
fn spread(px: &mut [f32]) {
    let (px, _) = px.as_chunks_mut::<3>();
    let (low, high) = px.iter().fold((1.0f32, 0.0f32), |(low, high), c| (low.min(c[0]), high.max(c[0])));
    for [l, ..] in px {
        let (all, here) = ((*l - 0.12) / 0.68, (*l - low) / (high - low).max(0.25));
        *l = (all + here) / 2.0;
    }
}

/// Colours get `more` times as strong, up to `most`.
fn picture(px: &[f32], [dark, bright]: [f32; 2], [more, most]: [f32; 2], milk: f32) -> ColorImage {
    let (px, _) = px.as_chunks::<3>();
    let color = |[l, a, b]: &[f32; 3]| {
        let l = lerp(dark..=bright, smooth(*l));
        let [r, g, b] = srgb(l, [*a, *b], (a.hypot(*b) * more).min(most))
            .map(|v| (lerp(v..=1.0, milk) * GAIN * 255.0).round() as u8);
        Color32::from_rgb(r, g, b)
    };
    ColorImage::new([W, H], px.iter().map(color).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::theme::{DANGER, TEXT, Tones, seed_tests::*};

    fn cover(left: [u8; 3], right: [u8; 3]) -> ColorImage {
        let px = (0..48 * 48).map(|i| if i % 48 < 24 { left } else { right });
        ColorImage::new([48, 48], px.map(|[r, g, b]| Color32::from_rgb(r, g, b)).collect())
    }

    /// Text has to be readable everywhere on a panel.
    fn check(p: &Pictures, t: Tones, what: &str) {
        let over = |c: Color32, back: Color32| back.blend(c);
        for y in 0..12 {
            for x in 0..16 {
                let back = p.seen(Pos2::new(x as f32 / 15.0, y as f32 / 11.0));
                for (name, ink, on, least) in [
                    ("text on a pressed field", TEXT, over(t.lifted, back), 6.0),
                    ("second lines", t.dim, back, 4.5),
                    ("second lines on a field", t.dim, over(t.raised, back), 4.5),
                    ("hints", t.faint, back, 4.5),
                    ("what's playing, on a field", t.live, over(t.raised, back), 4.5),
                    ("errors", DANGER, back, 4.5),
                ] {
                    let c = contrast(ink, on);
                    assert!(c >= least, "{name}: {c:.2} at {x} {y} for {what}");
                }
            }
        }
    }

    #[test]
    fn themes_are_readable() {
        for s in seeds().step_by(7) {
            check(&Pictures::of_colours(s), s.on_glass(), &format!("{s:?}"));
        }
    }

    #[test]
    fn covers_are_readable() {
        const ENDS: [u8; 3] = [0, 128, 255];
        let colours: Vec<[u8; 3]> =
            ENDS.iter().flat_map(|r| ENDS.iter().flat_map(move |g| ENDS.map(|b| [*r, *g, b]))).collect();
        for (i, left) in colours.iter().enumerate() {
            let right = colours[(i * 7 + 13) % colours.len()];
            check(
                &Pictures::of_cover(&cover(*left, right)),
                Seed::default().on_glass(),
                &format!("{left:?} {right:?}"),
            );
        }
    }

    #[test]
    fn grey_cover_glass() {
        let p = Pictures::of_cover(&cover([30; 3], [220; 3]));
        for c in p.open.pixels() {
            let (hi, lo) = (c.r().max(c.g()).max(c.b()), c.r().min(c.g()).min(c.b()));
            assert!(hi - lo <= 1, "{c:?}");
        }
        // dark stays darker than light, through glass too
        assert!(luminance(p.seen(Pos2::new(0.2, 0.9))) < luminance(p.seen(Pos2::new(0.8, 0.9))));
    }
}
