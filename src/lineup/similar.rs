//! Songs to go on with when the list is over

use super::Lineup;
use crate::model::{ArtistRef, Seen, Track};

/// Time for more when fewer are left
const FEW: usize = 5;
/// Spotify wants to know what was played last, up to this many.
const RECENT_MAX: usize = 50;
const ARTISTS_MAX: usize = 3;

/// What they should be similar to
pub struct Seed {
    /// URI of the list or song it started from
    pub origin: String,
    /// Of the last songs in that list
    pub artists: Vec<ArtistRef>,
    /// Oldest first
    pub recent: Vec<String>,
    pub had: Seen,
}

impl Lineup {
    /// The list is over, `rest` are similar songs.
    pub fn on_similar(&self) -> bool {
        self.seq.len() > self.listed && self.pos + 1 >= self.listed
    }

    pub fn running_low(&self) -> bool {
        // a repeated list starts over, and files just end
        let ends = (self.single || !self.repeat) && self.key != "local";
        self.managed && ends && self.seq.len() < self.pos + 1 + FEW
    }

    pub fn seed(&self) -> Option<Seed> {
        let last = &self.seq.last()?.uri;
        let mut artists: Vec<ArtistRef> = Vec::new();
        for a in self.seq[..self.listed].iter().rev().filter_map(|t| t.artists.first()) {
            if artists.len() < ARTISTS_MAX && !artists.iter().any(|b| b.name == a.name) {
                artists.push(a.clone());
            }
        }
        Some(Seed {
            origin: match self.key.split_once(':') {
                Some(("album" | "artist" | "playlist", _)) => format!("spotify:{}", self.key),
                _ => self.started_from().map_or(last, |t| &t.uri).clone(),
            },
            artists,
            recent: self.seq[self.seq.len().saturating_sub(RECENT_MAX)..].iter().map(|t| t.uri.clone()).collect(),
            had: self.had(),
        })
    }

    /// From Spotify's latest report
    pub fn suggest(&mut self, songs: Vec<Track>) {
        self.suggested = songs;
    }

    /// Returns whether there was anything new.
    pub fn add_suggested(&mut self) -> bool {
        let before = self.seq.len();
        let songs = std::mem::take(&mut self.suggested);
        self.add_similar(songs);
        self.seq.len() > before
    }

    pub fn add_similar(&mut self, songs: Vec<Track>) {
        let mut had = self.had();
        self.seq.extend(songs.into_iter().filter(|t| t.playable() && had.insert(t)));
    }

    /// These shouldn't be added again.
    fn had(&self) -> Seen {
        self.seq.iter().chain(&self.queue).chain(&self.taken_out).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::{super::tests::*, *};

    #[test]
    fn similar_after_a_song() {
        let mut l = song();
        assert!(l.running_low());
        l.suggest((0..9).map(|n| t(20 + n)).collect());
        assert!(l.add_suggested());
        assert!(l.on_similar() && !l.running_low());
        assert_eq!(coming(&l).1, [20, 21, 22, 23, 24, 25, 26, 27, 28]);
        l.suggest(vec![t(50)]);
        l.start("search", &[t(1)], &t(1), false, true);
        assert!(!l.add_suggested() && l.rest().next().is_none());
    }

    #[test]
    fn similar_after_a_list() {
        let mut l = album(8, 0);
        l.suggest(vec![t(20), t(21)]);
        assert!(!l.running_low());
        l.jump_rest(4);
        assert!(l.running_low());
        l.add_suggested();
        // not shown before the list is over
        assert_eq!(coming(&l).1, [6, 7]);
        l.set_shuffle(true);
        assert!(!coming(&l).1.contains(&20));
        l.set_shuffle(false);
        l.jump_rest(1);
        assert_eq!(coming(&l).1, [20, 21]);
        // a skipped one doesn't come back
        l.remove_rest(0);
        l.add_similar(vec![t(20), t(3), t(22)]);
        assert_eq!(coming(&l).1, [21, 22]);
    }

    #[test]
    fn similar_to_what() {
        let by = |n: usize, name: &str| Track {
            artists: vec![ArtistRef { name: name.into(), ..Default::default() }],
            ..t(n)
        };
        let list = [by(0, "A"), by(1, "B"), by(2, "C"), by(3, "B"), by(4, "D"), by(5, "D")];
        let mut l = Lineup::default();
        assert!(l.seed().is_none());
        let names = |s: &Seed| s.artists.iter().map(|a| a.name.clone()).collect::<Vec<_>>();

        l.start("playlist:p", &list, &list[1], false, false);
        l.add(t(9));
        l.add_similar(vec![by(20, "E")]);
        let s = l.seed().unwrap();
        assert_eq!((s.origin.as_str(), names(&s)), ("spotify:playlist:p", vec!["D".into(), "B".into(), "C".into()]));
        assert_eq!((s.recent.len(), s.recent[6].as_str()), (7, "spotify:track:20"));
        assert!(["0", "9", "20"].iter().all(|n| s.had.has_uri(&format!("spotify:track:{n}"))));

        // Spotify has no address for these, so it's the last song
        l.start("liked", &list, &list[1], false, false);
        assert_eq!(l.seed().unwrap().origin, "spotify:track:5");

        l.start("home:On repeat", &list, &list[1], false, true);
        l.add_similar(vec![by(20, "E"), by(21, "F")]);
        let s = l.seed().unwrap();
        assert_eq!((s.origin.as_str(), names(&s)), ("spotify:track:1", vec!["B".into()]));
    }

    #[test]
    fn same_song_from_another_release() {
        let named = |n: usize, name: &str| Track { name: name.into(), ..t(n) };
        let mut l = Lineup::default();
        l.start("search", &[named(0, "Song")], &named(0, "Song"), false, true);
        l.add_similar(vec![named(1, "Song - Live"), named(2, "Other"), named(3, "Other - Remastered 2011")]);
        assert_eq!(coming(&l).1, [2]);
    }

    #[test]
    fn stops_without_autoplay() {
        let mut l = album(2, 1);
        send(&mut l, &t(1));
        assert!(!l.needs_sync(), "nothing after this for Spotify either");
        // Spotify would go on with this, but it wasn't added
        l.suggest(vec![t(20)]);
        assert!(l.needs_sync() && l.next_song().is_none());
        // now it's next, but who knows if Spotify plays it first
        l.add(t(20));
        assert!(l.needs_sync());
    }
}
