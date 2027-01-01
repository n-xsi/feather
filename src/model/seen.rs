use super::{Track, fold, plain_title};
use std::collections::HashSet;

/// Songs that are there already. Knows them from other releases too.
#[derive(Clone, Default)]
pub struct Seen {
    uris: HashSet<String>,
    songs: HashSet<SongKey>,
}

/// Title and first artist
pub type SongKey = (String, String);

/// The same for all releases of a song
pub fn song_key(t: &Track) -> SongKey {
    let title = fold(plain_title(&t.name));
    // some titles are only symbols
    let title = if title.is_empty() { t.name.clone() } else { title };
    (title, t.artists.first().map(|a| fold(&a.name)).unwrap_or_default())
}

impl Seen {
    /// False if it was there.
    pub fn insert(&mut self, t: &Track) -> bool {
        let new_uri = self.uris.insert(t.uri.clone());
        self.songs.insert(song_key(t)) && new_uri
    }

    pub fn has_uri(&self, uri: &str) -> bool {
        self.uris.contains(uri)
    }
}

impl<'a> FromIterator<&'a Track> for Seen {
    fn from_iter<I: IntoIterator<Item = &'a Track>>(songs: I) -> Self {
        let mut seen = Self::default();
        for t in songs {
            seen.insert(t);
        }
        seen
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::ArtistRef;

    fn song(uri: &str, name: &str, artist: &str) -> Track {
        let artists = vec![ArtistRef { id: String::new(), name: artist.into() }];
        Track { uri: uri.into(), name: name.into(), artists, ..Default::default() }
    }

    #[test]
    fn other_releases() {
        let mut seen: Seen = [song("1", "Song", "A"), song("2", "???", "A")].iter().collect();
        assert!(!seen.insert(&song("1", "Renamed", "A")), "same address");
        assert!(!seen.insert(&song("3", "Song - Remastered 2011", "a")));
        assert!(!seen.insert(&song("4", "SONG (feat. B)", "A")));
        assert!(!seen.insert(&song("5", "???", "A")));
        assert!(seen.insert(&song("6", "!!!", "A")));
        assert!(seen.insert(&song("7", "Song", "B")), "a cover is another song");
        assert!(seen.has_uri("7") && !seen.has_uri("8"));
    }
}
