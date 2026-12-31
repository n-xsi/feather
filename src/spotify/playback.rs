//! What's playing, as the UI sees it.

use crate::model::Track;
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Repeat {
    #[default]
    Off,
    All,
    One,
}

impl Repeat {
    /// What the repeat button switches to.
    pub fn next(self) -> Self {
        match self {
            Repeat::Off => Repeat::All,
            Repeat::All => Repeat::One,
            Repeat::One => Repeat::Off,
        }
    }
}

/// A Spotify Connect device other than this PC.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Device {
    pub name: String,
    /// Spotify's word for it, in lower case: "smartphone", "computer", "speaker", "tv", ...
    pub kind: String,
}

#[derive(Clone)]
pub struct Playback {
    pub track: Option<Track>,
    pub playing: bool,
    pub loading: bool,
    pub position_ms: u64,
    pub stamp: Instant,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub volume: f32,
    pub context: Option<String>,
    /// Tracks the user queued.
    pub queue: Vec<Track>,
    /// The rest of the list being played.
    pub upcoming: Vec<Track>,
    /// Spotify's autoplay suggestions (after a single song, or when the list ends).
    pub autoplay: Vec<Track>,
    /// Started from a single song; autoplay follows it.
    pub radio: bool,
    /// How many tracks are left in the list (`upcoming` holds only the first of them).
    pub rest_total: usize,
    /// Another device (a phone, say) is the one playing: what's shown is what plays there.
    pub elsewhere: bool,
    /// Which device that is, when Spotify says.
    pub remote: Option<Device>,
}

impl Default for Playback {
    fn default() -> Self {
        Self {
            track: None,
            playing: false,
            loading: false,
            position_ms: 0,
            stamp: Instant::now(),
            shuffle: false,
            repeat: Repeat::Off,
            volume: 0.6,
            context: None,
            queue: Vec::new(),
            upcoming: Vec::new(),
            autoplay: Vec::new(),
            radio: false,
            rest_total: 0,
            elsewhere: false,
            remote: None,
        }
    }
}

impl Playback {
    pub fn position_now(&self) -> u64 {
        self.position_exact() as u64
    }

    /// The position in milliseconds, with fractions of them (for animations).
    pub fn position_exact(&self) -> f64 {
        let mut p = self.position_ms as f64;
        if self.playing && !self.loading {
            p += self.stamp.elapsed().as_secs_f64() * 1000.0;
        }
        let dur = self.track.as_ref().map(|t| t.duration_ms).unwrap_or(0);
        if dur > 0 { p.min(dur as f64) } else { p }
    }

    pub fn set_position(&mut self, ms: u64) {
        self.position_ms = ms;
        self.stamp = Instant::now();
    }

    pub fn pause(&mut self) {
        self.position_ms = self.position_now();
        self.playing = false;
    }

    pub fn resume(&mut self) {
        self.playing = true;
        self.stamp = Instant::now();
    }
}
