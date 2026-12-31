//! How the light moves through the words of a line as they're sung.

use crate::spotify::Word;

/// The light's edge is this wide, in text sizes, and the wave that lifts the text this long.
pub const SOFT: f32 = 1.5;
pub const WAVE: f32 = 4.0;

/// A moment in ms since the lane's first word, and how far the singing is by then, in points.
type Knot = (f32, f32);

/// How the singing moves along a lane: one smooth curve through the times of all its words, so
/// the light flows on from word to word instead of setting off and stopping at each.
pub struct Sweep {
    knots: Vec<Knot>,
    /// Speed at each knot.
    speed: Vec<f32>,
}

impl Sweep {
    /// Pauses between words shorter than this (ms) are passed over without stopping.
    const PAUSE: f32 = 280.0;

    /// `ends` is where each word ends, in points along the lane, for text of size `em`.
    pub fn new(words: &[Word], ends: &[f32], em: f32) -> Self {
        let first = words.first().map_or(0, |w| w.start);
        let at = |t: u64| t.saturating_sub(first) as f32;
        let total = ends.last().copied().unwrap_or(0.0);
        // It comes in from before the first word, and goes on past the last.
        let mut knots: Vec<Knot> = vec![(-300.0, -em * SOFT * 0.5), (0.0, 0.0)];
        for (k, (w, end)) in words.iter().zip(ends).enumerate() {
            let mut add = |t: f32, x: f32| {
                let last = knots[knots.len() - 1].0;
                knots.push((t.max(last + 20.0), x));
            };
            match words.get(k + 1) {
                Some(next) if at(next.start) - at(w.end) < Self::PAUSE => add(at(next.start), *end),
                Some(next) => {
                    add(at(w.end), *end);
                    add(at(next.start), *end);
                }
                None => {
                    add(at(w.end), total + em * SOFT * 0.4);
                    add(at(w.end) + 600.0, total + em * WAVE);
                }
            }
        }
        Sweep { speed: speeds(&knots), knots }
    }

    /// How far the light is at `t`: the singing, with the unevenness of quick syllables taken out.
    pub fn glide(&self, t: f32) -> f32 {
        const AROUND: [f32; 7] = [-90.0, -60.0, -30.0, 0.0, 30.0, 60.0, 90.0];
        AROUND.iter().map(|d| self.at(t + d)).sum::<f32>() / AROUND.len() as f32
    }

    /// How far the singing is at `t`.
    fn at(&self, t: f32) -> f32 {
        let i = self.knots.partition_point(|k| k.0 <= t);
        if i == 0 {
            return self.knots[0].1;
        }
        let Some(&(t1, x1)) = self.knots.get(i) else { return self.knots[i - 1].1 };
        let (t0, x0) = self.knots[i - 1];
        let h = t1 - t0;
        let u = (t - t0) / h;
        let (u2, u3) = (u * u, u * u * u);
        (2.0 * u3 - 3.0 * u2 + 1.0) * x0
            + (u3 - 2.0 * u2 + u) * h * self.speed[i - 1]
            + (3.0 * u2 - 2.0 * u3) * x1
            + (u3 - u2) * h * self.speed[i]
    }
}

/// Speeds at the knots that keep the curve from ever running backwards or past one.
fn speeds(knots: &[Knot]) -> Vec<f32> {
    let slope = |i: usize| (knots[i + 1].1 - knots[i].1) / (knots[i + 1].0 - knots[i].0);
    let speed = |i: usize| {
        if i == 0 || i + 1 == knots.len() {
            return 0.0;
        }
        let (a, b) = (slope(i - 1), slope(i));
        let (h0, h1) = (knots[i].0 - knots[i - 1].0, knots[i + 1].0 - knots[i].0);
        let (wa, wb) = (2.0 * h1 + h0, h1 + 2.0 * h0);
        if a <= 0.0 || b <= 0.0 { 0.0 } else { (wa + wb) / (wa / a + wb / b) }
    };
    (0..knots.len()).map(speed).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(times: &[(u64, u64)]) -> Vec<Word> {
        times.iter().map(|&(start, end)| Word { start, end, text: "la ".into() }).collect()
    }

    #[test]
    fn the_light_flows_through_the_words() {
        // Quick and slow words, a pause, words that overlap, one without a length.
        let w = words(&[(5000, 5100), (5150, 6000), (7000, 7200), (7100, 7400), (7400, 7400), (7400, 9000)]);
        let ends = [30.0, 90.0, 110.0, 150.0, 160.0, 220.0];
        let s = Sweep::new(&w, &ends, 20.0);
        // At a word's start the light is at its first letter; it waits out the pause before it.
        for (t, x) in [(0.0, 0.0), (150.0, 30.0), (1000.0, 90.0), (1500.0, 90.0), (2000.0, 90.0)] {
            assert!((s.at(t) - x).abs() < 0.01, "at {t}: {}", s.at(t));
        }
        assert!(s.at(4000.0) > 220.0);
        // It never goes back, and its speed changes little by little.
        let (mut last, mut v) = (s.glide(-500.0), 0.0);
        for i in 0..6000 {
            let x = s.glide(-500.0 + i as f32);
            let now = x - last;
            assert!(now > -1e-3, "back at {i}");
            assert!((now - v).abs() < 0.02, "jerk at {i}: {v} to {now}");
            (last, v) = (x, now);
        }
    }
}
