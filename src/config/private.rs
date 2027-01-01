use serde::{Deserialize, Serialize};

/// Older times don't matter, Spotify's recent songs rarely go back that far.
const KEEP_SECS: u64 = 60 * 24 * 3600;

/// Private mode, and when it was on before. Spotify's list of recent songs has those songs too, they
/// are left out by time.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Private(Vec<Span>);

/// In Unix seconds. No end while it's on.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
struct Span {
    from: u64,
    to: Option<u64>,
}

impl Span {
    fn has(&self, at: u64) -> bool {
        self.from <= at && self.to.is_none_or(|to| at <= to)
    }
}

impl Private {
    pub fn on(&self) -> bool {
        self.0.last().is_some_and(|s| s.to.is_none())
    }

    pub fn set(&mut self, on: bool, now: u64) {
        if on == self.on() {
            return;
        }
        if on {
            self.0.retain(|s| matters(s, now));
            self.0.push(Span { from: now, to: None });
        } else if let Some(s) = self.0.last_mut() {
            s.to = Some(now);
        }
    }

    pub fn covers(&self, at: u64) -> bool {
        self.0.iter().any(|s| s.has(at))
    }

    /// Spotify only gives one time for a song, mostly when it ended.
    pub fn covers_play(&self, at: u64, duration_ms: u64) -> bool {
        self.covers(at) || self.covers(at.saturating_sub(duration_ms / 1000))
    }

    /// On, or it was not long ago
    pub fn lately(&self, now: u64) -> bool {
        self.0.iter().any(|s| matters(s, now))
    }
}

fn matters(s: &Span, now: u64) -> bool {
    s.to.is_none_or(|to| to + KEEP_SECS > now)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_when() {
        let mut p = Private::default();
        assert!(!p.on() && !p.covers(100) && !p.lately(100));
        p.set(true, 1000);
        p.set(true, 1500);
        assert!(p.on() && p.covers(1000) && p.covers(9999) && !p.covers(999));
        p.set(false, 2000);
        assert!(!p.on() && p.covers(1400) && !p.covers(2001));
        // started while it was on, or ended
        assert!(p.covers_play(2100, 180_000) && p.covers_play(1010, 180_000));
        assert!(!p.covers_play(2300, 180_000) && !p.covers_play(900, 180_000));

        let later = 2000 + KEEP_SECS;
        assert!(p.lately(later - 1) && !p.lately(later));
        p.set(true, later);
        assert!(!p.covers(1400), "dropped, it's too long ago");
    }

    #[test]
    fn survives_restart() {
        let mut p = Private::default();
        p.set(true, 5);
        let saved = serde_json::to_string(&p).unwrap();
        assert_eq!(saved, r#"[{"from":5,"to":null}]"#);
        assert!(serde_json::from_str::<Private>(&saved).unwrap().on());
    }
}
