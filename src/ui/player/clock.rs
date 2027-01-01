use crate::spotify::Playback;

/// The player's reports are always a bit off, songs start a moment after they're announced for
/// example. This runs a little faster or slower to catch up, so nothing jumps.
#[derive(Default)]
pub struct SongClock {
    /// URI
    song: String,
    ms: f64,
    /// In egui's time
    at: f64,
}

impl SongClock {
    /// More than this is a seek.
    const JUMP_MS: f64 = 1500.0;

    pub fn follow(&mut self, pb: &Playback, now: f64) {
        let song = pb.track.as_ref().map_or("", |t| &t.uri);
        let (dt, real) = (now - self.at, pb.position_exact());
        // after a break nobody saw the old position, so it can jump
        let known = self.song == song && dt <= 1.0;
        self.ms = if known { tick(self.ms, real, dt, pb.playing && !pb.loading) } else { real };
        self.at = now;
        if self.song != song {
            self.song = song.to_owned();
        }
    }

    /// For seeks, also short ones
    pub fn jump(&mut self, ms: u64) {
        self.ms = ms as f64;
    }

    /// With fractions
    pub fn ms(&self) -> f64 {
        self.ms
    }
}

/// `real` is the player's position. Both are in ms, `dt` in seconds.
fn tick(clock: f64, real: f64, dt: f64, playing: bool) -> f64 {
    let step = if playing { dt * 1000.0 } else { 0.0 };
    let off = real - (clock + step);
    if off.abs() > SongClock::JUMP_MS {
        return real;
    }
    clock + (step + off * (1.0 - (-dt * 3.0).exp())).clamp(step * 0.5, step * 1.8)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Track;
    use std::time::Instant;

    #[test]
    fn catches_up_smoothly() {
        // 80 ms behind, then 90 ahead, then a second behind
        let (mut clock, mut real) = (10_000.0, 9_920.0);
        for i in 0..1500 {
            real += match i {
                300 => 98.0,
                600 => -992.0,
                _ => 8.0,
            };
            let next = tick(clock, real, 0.008, true);
            assert!((4.0..=14.4).contains(&(next - clock)), "step {}", next - clock);
            clock = next;
        }
        assert!((clock - real).abs() < 2.0);
        // seeks are immediate, and nothing moves while paused
        assert_eq!(tick(clock, 60_000.0, 0.008, true), 60_000.0);
        assert_eq!(tick(5000.0, 5060.0, 0.008, false), 5000.0);
    }

    #[test]
    fn new_song_in_place() {
        let on = |uri: &str, position_ms| Playback {
            track: Some(Track { uri: uri.into(), duration_ms: 200_000, ..Default::default() }),
            position_ms,
            stamp: Instant::now(),
            ..Default::default()
        };
        let mut c = SongClock::default();
        c.follow(&on("a", 61_000), 1.0);
        assert_eq!(c.ms(), 61_000.0);
        c.follow(&on("b", 60_900), 1.1);
        assert_eq!(c.ms(), 60_900.0);
        // 200 ms off isn't a seek, unless someone asked for it
        c.follow(&on("b", 61_100), 1.2);
        assert_eq!(c.ms(), 60_900.0);
        c.jump(61_100);
        assert_eq!(c.ms(), 61_100.0);
    }
}
