//! OKLab, a way to write colours where equal steps look equal whatever the hue: how light a colour
//! is (`l`), and its hue and strength together (`a` and `b`, both zero for grey).

use eframe::egui::Color32;

/// sRGB (0..1) to OKLab.
pub fn oklab(c: [f32; 3]) -> [f32; 3] {
    let [r, g, b] = c.map(|v| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) });
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// OKLab to linear sRGB, which may lie outside 0..1.
fn linear(l: f32, a: f32, b: f32) -> [f32; 3] {
    let p = |v: f32| v * v * v;
    let (x, y, z) = (
        p(l + 0.396_337_78 * a + 0.215_803_76 * b),
        p(l - 0.105_561_346 * a - 0.063_854_17 * b),
        p(l - 0.089_484_18 * a - 1.291_485_5 * b),
    );
    [
        4.076_741_7 * x - 3.307_711_6 * y + 0.230_969_94 * z,
        -1.268_438 * x + 2.609_757_4 * y - 0.341_319_4 * z,
        -0.004_196_086_3 * x - 0.703_418_6 * y + 1.707_614_7 * z,
    ]
}

/// The colour of lightness `l` in the hue of `ab`, as strong as `chroma` or as the screen can show.
pub fn paint(l: f32, ab: [f32; 2], chroma: f32) -> Color32 {
    let [r, g, b] = srgb(l, ab, chroma).map(|v| (v * 255.0).round() as u8);
    Color32::from_rgb(r, g, b)
}

/// The same as red, green and blue, 0..1.
pub fn srgb(l: f32, ab: [f32; 2], chroma: f32) -> [f32; 3] {
    let len = ab[0].hypot(ab[1]).max(1e-6);
    let mut c = chroma;
    let mut rgb = linear(l, ab[0] / len * c, ab[1] / len * c);
    while c > 0.001 && rgb.iter().any(|v| !(-0.0005..=1.0005).contains(v)) {
        c *= 0.94;
        rgb = linear(l, ab[0] / len * c, ab[1] / len * c);
    }
    rgb.map(|v| {
        let v = v.clamp(0.0, 1.0);
        if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours_survive_the_round_trip() {
        for c in [[0.2, 0.5, 0.3], [0.9, 0.1, 0.1], [0.05, 0.05, 0.4], [0.5, 0.5, 0.5]] {
            let [l, a, b] = oklab(c);
            let out = paint(l, [a, b], a.hypot(b));
            for (v, w) in c.iter().zip([out.r(), out.g(), out.b()]) {
                assert!((v * 255.0 - w as f32).abs() < 1.5, "{c:?} became {out:?}");
            }
        }
    }
}
