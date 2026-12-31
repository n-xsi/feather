//! Blurring, done on the CPU: egui can't, so what's blurred is made once as a small texture and then
//! drawn like any other image.

use eframe::egui::{Color32, ColorImage};

/// Gaussian blur of `n`-channel pixels, in place. Edges repeat outwards.
pub fn gaussian(px: &mut [f32], w: usize, h: usize, n: usize, sigma: f32) {
    if w == 0 || h == 0 || sigma < 0.1 {
        return;
    }
    let r = (sigma * 3.0).ceil() as usize;
    let k: Vec<f32> = (0..=r).map(|i| (-((i * i) as f32) / (2.0 * sigma * sigma)).exp()).collect();
    let total = k[0] + 2.0 * k[1..].iter().sum::<f32>();
    let k: Vec<f32> = k.into_iter().map(|v| v / total).collect();
    let mut line = vec![0.0f32; w.max(h) * n];
    // Along one row or column: `step` floats from one pixel to the next.
    let mut pass = |px: &mut [f32], start: usize, step: usize, len: usize| {
        for i in 0..len {
            for c in 0..n {
                let get = |j: usize| px[start + j * step + c];
                let mut v = get(i) * k[0];
                for (d, kd) in k.iter().enumerate().skip(1) {
                    v += (get(i.saturating_sub(d)) + get((i + d).min(len - 1))) * kd;
                }
                line[i * n + c] = v;
            }
        }
        for i in 0..len {
            px[start + i * step..][..n].copy_from_slice(&line[i * n..][..n]);
        }
    };
    for y in 0..h {
        pass(px, y * w * n, n, w);
    }
    for x in 0..w {
        pass(px, x * n, w * n, h);
    }
}

/// A picture blurred to soft shapes; `sigma` is a fraction of its width.
pub fn blurred(img: &ColorImage, sigma: f32) -> ColorImage {
    let [w, h] = img.resolution();
    let mut px: Vec<f32> = img.pixels().iter().flat_map(|c| [c.r(), c.g(), c.b()]).map(|v| v as f32).collect();
    gaussian(&mut px, w, h, 3, sigma * w as f32);
    let (px, _) = px.as_chunks::<3>();
    let out = px.iter().map(|[r, g, b]| Color32::from_rgb(r.round() as u8, g.round() as u8, b.round() as u8));
    ColorImage::new([w, h], out.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blur_keeps_the_total_and_spreads_out() {
        let (w, h) = (41, 31);
        let mut px = vec![0.0; w * h];
        px[15 * w + 20] = 100.0;
        gaussian(&mut px, w, h, 1, 2.0);
        assert!((px.iter().sum::<f32>() - 100.0).abs() < 0.5);
        assert!(px[15 * w + 20] < 10.0 && px[15 * w + 22] > 1.0);
        // The same in every direction.
        assert!((px[15 * w + 23] - px[12 * w + 20]).abs() < 1e-3);
        // A flat picture stays flat, edges included.
        let mut flat = vec![7.0; 9 * 5 * 3];
        gaussian(&mut flat, 9, 5, 3, 3.0);
        assert!(flat.iter().all(|v| (v - 7.0).abs() < 1e-3));
    }
}
