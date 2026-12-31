//! What Feather plays, in the terms MPRIS uses.

use crate::{
    config, local,
    model::Track,
    spotify::{Playback, Repeat},
};
use std::collections::HashMap;
use zbus::zvariant::{ObjectPath, Value};

/// The track id MPRIS sets aside for "nothing".
const NO_TRACK: &str = "/org/mpris/MediaPlayer2/TrackList/NoTrack";
/// A position further than this from where playback should be by now is a seek.
const JUMP_MS: f64 = 1000.0;

/// The properties that differ between two states.
pub(super) fn changes(old: &Playback, new: &Playback) -> HashMap<&'static str, Value<'static>> {
    let mut out: HashMap<&'static str, Value<'static>> = HashMap::new();
    if status(old) != status(new) {
        out.insert("PlaybackStatus", status(new).into());
    }
    if old.repeat != new.repeat {
        out.insert("LoopStatus", loop_status(new.repeat).into());
    }
    if old.shuffle != new.shuffle {
        out.insert("Shuffle", new.shuffle.into());
    }
    if old.volume != new.volume {
        out.insert("Volume", f64::from(new.volume).into());
    }
    let (was, is) = (metadata(old.track.as_ref()), metadata(new.track.as_ref()));
    if was != is {
        out.insert("Metadata", is.into());
    }
    if old.track.is_some() != new.track.is_some() {
        for p in ["CanGoNext", "CanGoPrevious", "CanPlay", "CanPause", "CanSeek"] {
            out.insert(p, new.track.is_some().into());
        }
    }
    out
}

/// Whether the same song is now somewhere it wouldn't have got to by just playing.
pub(super) fn jumped(old: &Playback, new: &Playback) -> bool {
    let uri = |p: &Playback| p.track.as_ref().map(|t| t.uri.clone());
    uri(old).is_some() && uri(old) == uri(new) && (old.position_exact() - new.position_exact()).abs() > JUMP_MS
}

pub(super) fn micros(ms: u64) -> i64 {
    i64::try_from(ms.saturating_mul(1000)).unwrap_or(i64::MAX)
}

pub(super) fn status(p: &Playback) -> &'static str {
    match (&p.track, p.playing) {
        (None, _) => "Stopped",
        (_, true) => "Playing",
        _ => "Paused",
    }
}

pub(super) fn loop_status(r: Repeat) -> &'static str {
    match r {
        Repeat::Off => "None",
        Repeat::All => "Playlist",
        Repeat::One => "Track",
    }
}

pub(super) fn track_id(t: Option<&Track>) -> ObjectPath<'static> {
    let path = t.map(|t| format!("/dev/nxsi/feather/track/{}", config::hash_name(&t.uri)));
    path.and_then(|p| ObjectPath::try_from(p).ok()).unwrap_or_else(|| ObjectPath::from_static_str_unchecked(NO_TRACK))
}

pub(super) fn metadata(t: Option<&Track>) -> HashMap<String, Value<'static>> {
    let mut m = HashMap::from([("mpris:trackid".to_owned(), Value::from(track_id(t)))]);
    let Some(t) = t else { return m };
    m.insert("xesam:title".into(), t.name.clone().into());
    m.insert("xesam:artist".into(), t.artists.iter().map(|a| a.name.clone()).collect::<Vec<_>>().into());
    if t.duration_ms > 0 {
        m.insert("mpris:length".into(), micros(t.duration_ms).into());
    }
    if let Some(al) = t.album.as_ref().filter(|a| !a.name.is_empty()) {
        m.insert("xesam:album".into(), al.name.clone().into());
    }
    if let Some(url) = t.image(300) {
        m.insert("mpris:artUrl".into(), escaped(&url).into());
    }
    match local::path_of(&t.uri) {
        Some(p) => {
            m.insert("xesam:url".into(), escaped(&format!("file://{}", p.display())).into());
        }
        None if !t.id.is_empty() => {
            m.insert("xesam:url".into(), format!("https://open.spotify.com/track/{}", t.id).into());
        }
        None => {}
    }
    m
}

/// A `file://` address with everything but plain characters escaped (other addresses are as given).
fn escaped(url: &str) -> String {
    let Some(path) = url.strip_prefix("file://") else { return url.to_owned() };
    let mut out = String::from("file://");
    for b in path.bytes() {
        if b.is_ascii_alphanumeric() || b"/-_.~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing(uri: &str, at: u64) -> Playback {
        let track = Track { uri: uri.into(), name: uri.into(), duration_ms: 200_000, ..Default::default() };
        Playback { track: Some(track), playing: true, position_ms: at, ..Default::default() }
    }

    #[test]
    fn only_what_changed_is_announced() {
        let a = playing("spotify:track:a", 0);
        assert!(changes(&a, &a.clone()).is_empty());
        let paused = Playback { playing: false, ..a.clone() };
        assert_eq!(changes(&a, &paused).into_keys().collect::<Vec<_>>(), ["PlaybackStatus"]);
        assert!(changes(&a, &playing("spotify:track:b", 0)).contains_key("Metadata"));
        assert!(changes(&Playback::default(), &a).contains_key("CanPlay"));
    }

    #[test]
    fn seeks_are_told_from_playing_on_and_from_new_songs() {
        let a = playing("a", 10_000);
        assert!(!jumped(&a, &playing("a", 10_300)));
        assert!(jumped(&a, &playing("a", 60_000)));
        assert!(!jumped(&a, &playing("b", 60_000)));
    }

    #[test]
    fn file_addresses_are_escaped() {
        assert_eq!(escaped("file:///m/A b#1é.mp3"), "file:///m/A%20b%231%C3%A9.mp3");
        assert_eq!(escaped("https://i.scdn.co/image/a?b"), "https://i.scdn.co/image/a?b");
    }

    #[test]
    fn nothing_playing_still_has_a_track_id() {
        assert_eq!(track_id(None).as_str(), NO_TRACK);
        assert_eq!(metadata(None).len(), 1);
        assert_eq!(status(&Playback::default()), "Stopped");
    }
}
