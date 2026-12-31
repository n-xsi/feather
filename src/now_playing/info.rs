//! What macOS shows as playing.

use super::COVER_PX;
use crate::{model::Track, spotify::Playback};
use block2::RcBlock;
use objc2::{AnyThread, rc::Retained, runtime::AnyObject};
use objc2_app_kit::NSImage;
use objc2_core_foundation::CGSize;
use objc2_foundation::{NSData, NSMutableDictionary, NSNumber, NSString};
use objc2_media_player::*;
use std::ptr::NonNull;

/// A position further than this from where playback should be by now is a seek.
const JUMP_MS: f64 = 1000.0;

/// What was last handed to macOS.
#[derive(Default)]
pub(super) struct Shown {
    pb: Playback,
    /// The address of the current song's cover, and the cover once it's loaded.
    cover_url: Option<String>,
    cover: Option<Retained<MPMediaItemArtwork>>,
}

impl Shown {
    /// Shows `pb`. Returns the address of a cover to load, if the song has a new one.
    pub fn update(&mut self, pb: &Playback) -> Option<String> {
        let same = !differs(&self.pb, pb);
        self.pb = pb.clone();
        let url = pb.track.as_ref().and_then(|t| t.image(COVER_PX));
        let load = if url == self.cover_url {
            None
        } else {
            self.cover = None;
            self.cover_url = url.clone();
            url
        };
        if !same || load.is_some() {
            self.show(pb);
        }
        load
    }

    /// The cover at `url` has loaded: it's shown if that's still the current one.
    pub fn cover(&mut self, url: &str, bytes: &[u8], pb: &Playback) {
        if self.cover_url.as_deref() == Some(url) {
            self.cover = artwork(bytes);
            self.show(pb);
        }
    }

    fn show(&self, pb: &Playback) {
        // Safety: the values are of the types macOS expects for their keys.
        unsafe {
            let center = MPNowPlayingInfoCenter::defaultCenter();
            match &pb.track {
                Some(t) => center.setNowPlayingInfo(Some(&*self.describe(t, pb))),
                None => center.setNowPlayingInfo(None),
            }
            center.setPlaybackState(state(pb));
        }
    }

    /// Safety: only reads constants of the framework.
    unsafe fn describe(&self, t: &Track, pb: &Playback) -> Retained<NSMutableDictionary<NSString, AnyObject>> {
        let d = NSMutableDictionary::<NSString, AnyObject>::new();
        let text = |key: &NSString, s: &str| {
            if !s.is_empty() {
                d.insert(key, &NSString::from_str(s));
            }
        };
        let number = |key: &NSString, n: f64| d.insert(key, &NSNumber::new_f64(n));
        let artists: Vec<_> = t.artists.iter().map(|a| a.name.as_str()).collect();
        unsafe {
            text(MPMediaItemPropertyTitle, &t.name);
            text(MPMediaItemPropertyArtist, &artists.join(", "));
            text(MPMediaItemPropertyAlbumTitle, t.album.as_ref().map_or("", |a| &a.name));
            if t.duration_ms > 0 {
                number(MPMediaItemPropertyPlaybackDuration, t.duration_ms as f64 / 1000.0);
            }
            // macOS counts on from here by itself, at this rate.
            number(MPNowPlayingInfoPropertyElapsedPlaybackTime, pb.position_exact() / 1000.0);
            number(MPNowPlayingInfoPropertyPlaybackRate, if moving(pb) { 1.0 } else { 0.0 });
            number(MPNowPlayingInfoPropertyDefaultPlaybackRate, 1.0);
            d.insert(MPNowPlayingInfoPropertyMediaType, &NSNumber::new_usize(MPNowPlayingInfoMediaType::Audio.0));
            if let Some(cover) = &self.cover {
                d.insert(MPMediaItemPropertyArtwork, cover);
            }
        }
        d
    }
}

fn state(pb: &Playback) -> MPNowPlayingPlaybackState {
    match (&pb.track, pb.playing) {
        (None, _) => MPNowPlayingPlaybackState::Stopped,
        (_, true) => MPNowPlayingPlaybackState::Playing,
        _ => MPNowPlayingPlaybackState::Paused,
    }
}

/// Whether the position moves on by itself.
fn moving(pb: &Playback) -> bool {
    pb.playing && !pb.loading
}

/// Whether macOS has to be told: not just because time passed, or something it doesn't show changed.
fn differs(old: &Playback, new: &Playback) -> bool {
    let song = |p: &Playback| {
        p.track.as_ref().map(|t| {
            let artists: Vec<_> = t.artists.iter().map(|a| a.name.clone()).collect();
            (t.uri.clone(), t.name.clone(), t.duration_ms, artists, t.album.as_ref().map(|a| a.name.clone()))
        })
    };
    song(old) != song(new)
        || old.playing != new.playing
        || moving(old) != moving(new)
        || (old.position_exact() - new.position_exact()).abs() > JUMP_MS
}

fn artwork(bytes: &[u8]) -> Option<Retained<MPMediaItemArtwork>> {
    let image = NSImage::initWithData(NSImage::alloc(), &NSData::with_bytes(bytes))?;
    let size: CGSize = image.size();
    let handler = RcBlock::new(move |_: CGSize| NonNull::from(&*image));
    // Safety: the block keeps the image, so what it returns stays valid as long as the artwork does.
    Some(unsafe { MPMediaItemArtwork::initWithBoundsSize_requestHandler(MPMediaItemArtwork::alloc(), size, &handler) })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn playing(uri: &str, at: u64) -> Playback {
        let track = Track { uri: uri.into(), name: uri.into(), duration_ms: 200_000, ..Default::default() };
        Playback { track: Some(track), playing: true, position_ms: at, ..Default::default() }
    }

    #[test]
    fn only_told_about_what_it_shows() {
        let a = playing("a", 10_000);
        assert!(!differs(&a, &playing("a", 10_300)));
        assert!(!differs(&a, &Playback { volume: 0.1, shuffle: true, ..a.clone() }));
        assert!(differs(&a, &playing("a", 60_000)));
        assert!(differs(&a, &playing("b", 10_000)));
        assert!(differs(&a, &Playback { playing: false, ..a.clone() }));
        assert!(differs(&a, &Playback { loading: true, ..a.clone() }));
        assert!(differs(&Playback::default(), &a));
    }

    #[test]
    fn states() {
        let a = playing("a", 0);
        assert_eq!(state(&a), MPNowPlayingPlaybackState::Playing);
        assert_eq!(state(&Playback { playing: false, ..a }), MPNowPlayingPlaybackState::Paused);
        assert_eq!(state(&Playback::default()), MPNowPlayingPlaybackState::Stopped);
    }
}
