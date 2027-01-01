use eframe::egui::Color32;

#[derive(Clone, Copy, Debug, Default)]
pub struct Spring {
    pub x: f32,
    v: f32,
}

impl Spring {
    pub fn at(x: f32) -> Self {
        Spring { x, v: 0.0 }
    }

    /// Returns whether it's still moving.
    pub fn pull(&mut self, to: f32, stiffness: f32, damping: f32, dt: f32) -> bool {
        // small steps, or it blows up after a long frame
        let n = (dt / 0.004).ceil().clamp(1.0, 60.0);
        let h = dt.min(0.24) / n;
        for _ in 0..n as u32 {
            self.v += (stiffness * (to - self.x) - damping * self.v) * h;
            self.x += self.v * h;
        }
        let range = to.abs().max(1.0);
        if (to - self.x).abs() < 0.0005 * range && self.v.abs() < 0.005 * range {
            *self = Spring::at(to);
            return false;
        }
        true
    }
}

/// Slow at both ends
pub fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Works with transparent colours too.
pub fn lerp_color(a: Color32, b: Color32, t: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spring_settles() {
        for dt in [0.001, 0.016, 0.1, 5.0] {
            let mut s = Spring::at(0.0);
            let mut n = 0;
            while s.pull(300.0, 210.0, 24.0, dt) {
                n += 1;
                assert!(n < 5000 && s.x.is_finite() && s.x < 400.0, "dt {dt}: {s:?}");
            }
            assert_eq!(s.x, 300.0);
        }
    }
}
