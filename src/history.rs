//! A song counts as played after 30 seconds, or half of it if it's short. Same as Spotify.

use serde::{Deserialize, Serialize};

use crate::{config::Private, model::Track};

const MAX: usize = 3000;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Played {
    pub track: Track,
    /// Unix seconds
    pub at: u64,
    /// Key of the playlist, album, ... it was played from
    pub context: Option<String>,
}

fn path() -> std::path::PathBuf {
    crate::config::data_dir().join("history.json")
}

pub fn load() -> Vec<Played> {
    std::fs::read(path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

pub fn save(list: &[Played]) {
    if let Ok(b) = serde_json::to_vec(list) {
        let p = path();
        let tmp = p.with_extension("json.tmp");
        if std::fs::write(&tmp, b).is_ok() {
            let _ = std::fs::rename(tmp, p);
        }
    }
}

pub fn push(list: &mut Vec<Played>, p: Played) {
    list.insert(0, p);
    list.truncate(MAX);
}

/// Adds Spotify's recent plays. The same song within 15 minutes is the one we have.
pub fn merge(list: &mut Vec<Played>, more: Vec<Played>) -> bool {
    let mut added = false;
    for p in more {
        let dup = list.iter().any(|q| q.track.uri == p.track.uri && q.at.abs_diff(p.at) < 15 * 60);
        if !dup && !p.track.uri.is_empty() {
            list.push(p);
            added = true;
        }
    }
    if added {
        list.sort_by_key(|p| std::cmp::Reverse(p.at));
        list.truncate(MAX);
    }
    added
}

/// From Spotify's recent plays. Returns whether there were any.
pub fn leave_out_private(v: &mut serde_json::Value, private: &Private) -> bool {
    let Some(items) = v.get_mut("items").and_then(|i| i.as_array_mut()) else { return false };
    let all = items.len();
    items.retain(|e| {
        let at = e["played_at"].as_str().and_then(parse_time);
        at.is_none_or(|at| !private.covers_play(at, e["track"]["duration_ms"].as_u64().unwrap_or(0)))
    });
    items.len() < all
}

pub fn from_spotify(v: &serde_json::Value) -> Vec<Played> {
    let Some(items) = v.get("items").and_then(|i| i.as_array()) else { return Vec::new() };
    items
        .iter()
        .filter_map(|e| {
            let track: Track = serde_json::from_value(e.get("track")?.clone()).ok()?;
            let at = parse_time(e.get("played_at")?.as_str()?)?;
            let context = e.pointer("/context/uri").and_then(|u| u.as_str()).and_then(|u| {
                let mut it = u.split(':');
                let (_, kind, id) = (it.next()?, it.next()?, it.next()?);
                matches!(kind, "playlist" | "album" | "artist").then(|| format!("{kind}:{id}"))
            });
            Some(Played { track, at, context })
        })
        .collect()
}

/// RFC 3339, like `2026-12-13T17:00:41.123Z`
fn parse_time(s: &str) -> Option<u64> {
    chrono::DateTime::parse_from_rfc3339(s).ok().map(|d| d.timestamp().max(0) as u64)
}

pub fn counts_after(duration_ms: u64) -> u64 {
    if duration_ms == 0 { 30_000 } else { 30_000.min(duration_ms / 2) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_after_half() {
        assert_eq!(counts_after(200_000), 30_000);
        assert_eq!(counts_after(40_000), 20_000);
        assert_eq!(counts_after(0), 30_000);
    }

    #[test]
    fn merge_skips_duplicates() {
        let t = |u: &str| Track { uri: u.into(), ..Default::default() };
        let mut l = vec![Played { track: t("a"), at: 1000, context: None }];
        let more = vec![
            Played { track: t("a"), at: 1200, context: None },
            Played { track: t("b"), at: 900, context: None },
            Played { track: t("a"), at: 10_000, context: None },
        ];
        assert!(merge(&mut l, more));
        let ats: Vec<u64> = l.iter().map(|p| p.at).collect();
        assert_eq!(ats, vec![10_000, 1000, 900]);
        assert_eq!(parse_time("1970-01-01T00:01:40.500Z"), Some(100));
    }

    #[test]
    fn leaves_out_private_plays() {
        let play = |id: &str, at: &str| {
            let track = serde_json::json!({ "id": id, "uri": id, "duration_ms": 180_000 });
            serde_json::json!({ "track": track, "played_at": at })
        };
        let mut private = Private::default();
        private.set(true, 1000);
        private.set(false, 2000);
        let mut v = serde_json::json!({ "items": [
            play("after", "1970-01-01T00:40:00Z"),
            play("private", "1970-01-01T00:20:00Z"),
            play("before", "1970-01-01T00:10:00Z"),
        ] });
        assert!(leave_out_private(&mut v, &private));
        let left: Vec<String> = from_spotify(&v).into_iter().map(|p| p.track.id).collect();
        assert_eq!(left, ["after", "before"]);
        assert!(!leave_out_private(&mut v, &private), "nothing more to leave out");
    }

    #[test]
    fn newest_first() {
        let mut l = Vec::new();
        for i in 0..(MAX as u64 + 5) {
            push(&mut l, Played { at: i, ..Default::default() });
        }
        assert_eq!(l.len(), MAX);
        assert_eq!(l[0].at, MAX as u64 + 4);
    }
}
