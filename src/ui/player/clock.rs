//! Where in the song it is, as everything on screen shows it.

use crate::spotify::Playback;

/// The player reports its position now and then, a little off from where it was expected: a song
/// starts a moment after it's announced, for one. This clock makes up for that by running slightly
/// faster or slower, so nothing on screen jumps.
#[derive(Default)]
pub struct SongClock {
    /// The song it's for (its URI).
    song: String,
    ms: f64,
    /// When that was, in egui's time.
    at: f64,
}

impl SongClock {
    /// Further off than this, someone went to another part of the song.
    const JUMP_MS: f64 = 1500.0;

    /// Move on to this frame.
    pub fn follow(&mut self, pb: &Playback, now: f64) {
        let song = pb.track.as_ref().map_or("", |t| &t.uri);
        let (dt, real) = (now - self.at, pb.position_exact());
        // (Nothing was drawn for a while: nobody saw where it was.)
        let known = self.song == song && dt <= 1.0;
        self.ms = if known { tick(self.ms, real, dt, pb.playing && !pb.loading) } else { real };
        self.at = now;
        if self.song != song {
            self.song = song.to_owned();
        }
    }

    /// Someone goes to another part of the song, however near.
    pub fn jump(&mut self, ms: u64) {
        self.ms = ms as f64;
    }

    /// The position in ms, with fractions of them.
    pub fn ms(&self) -> f64 {
        self.ms
    }
}

/// The clock's next time, `dt` seconds after `clock`, when the player's is `real` (both in ms).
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
    fn small_errors_are_made_up_for_smoothly() {
        // The player says it's 80 ms behind of what was expected, then 90 ms ahead, then a second
        // behind.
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
        // Going elsewhere in the song is immediate, and nothing moves while paused.
        assert_eq!(tick(clock, 60_000.0, 0.008, true), 60_000.0);
        assert_eq!(tick(5000.0, 5060.0, 0.008, false), 5000.0);
    }

    #[test]
    fn another_song_starts_in_place() {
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
        // The same song a moment later: 200 ms off isn't a jump, but choosing to go there is.
        c.follow(&on("b", 61_100), 1.2);
        assert_eq!(c.ms(), 60_900.0);
        c.jump(61_100);
        assert_eq!(c.ms(), 61_100.0);
    }
}
