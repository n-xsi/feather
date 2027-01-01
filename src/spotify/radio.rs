//! Songs to follow a single one when Spotify's autoplay doesn't. New developer apps can't use the
//! recommendation endpoints, so it searches for the artists and their genres and adds the user's
//! top tracks. Mixed so no artist plays twice in a row.

use super::api::{Api, urlencode};
use crate::{
    clock, lineup,
    model::{self, Artist, ArtistRef, Track},
};
use std::collections::HashSet;

const BATCH: usize = 20;

impl Api {
    pub async fn radio(&self, seed: &Track, exclude: &HashSet<String>) -> Vec<Track> {
        let artists: Vec<&ArtistRef> = seed.artists.iter().filter(|a| !a.id.is_empty()).take(2).collect();
        let offset = (exclude.len() / BATCH * 10).min(40);

        let mut sources: Vec<Vec<Track>> = Vec::new();
        for a in &artists {
            sources.push(self.search_tracks(&format!("artist:\"{}\"", a.name), offset).await);
        }

        let mut genres: Vec<String> = Vec::new();
        for a in &artists {
            if let Ok(v) = self.get(&format!("/artists/{}", a.id)).await {
                let artist: Artist = serde_json::from_value(v).unwrap_or_default();
                for g in artist.genres {
                    if !genres.contains(&g) {
                        genres.push(g);
                    }
                }
            }
        }
        for g in genres.iter().take(3) {
            let random = (clock::now_ms() % 5) as usize * 10;
            sources.push(self.search_tracks(&format!("genre:\"{g}\""), random).await);
        }

        // the user's own top tracks, in case there's not much else
        if let Ok(v) = self.get("/me/top/tracks?limit=30&time_range=short_term").await {
            let mut top = model::page::<Track>(&v, None).items;
            lineup::shuffle_in_place(&mut top);
            sources.push(top);
        }

        mix(seed, sources, exclude, BATCH)
    }

    async fn search_tracks(&self, q: &str, offset: usize) -> Vec<Track> {
        let url = format!("/search?type=track&limit=10&offset={offset}&q={}", urlencode(q));
        match self.get(&url).await {
            Ok(v) => model::page::<Track>(&v["tracks"], None).items,
            Err(e) => {
                log::warn!("radio search \"{q}\" failed: {e:#}");
                Vec::new()
            }
        }
    }
}

/// Takes from `sources` in turn. Skips repeats, also from other releases, and tries not to play one
/// artist twice in a row.
fn mix(seed: &Track, mut sources: Vec<Vec<Track>>, exclude: &HashSet<String>, max: usize) -> Vec<Track> {
    let key = |t: &Track| {
        let artist = t.artists.first().map(|a| a.name.to_lowercase()).unwrap_or_default();
        (t.name.to_lowercase(), artist)
    };
    let mut seen_uri: HashSet<String> = exclude.clone();
    seen_uri.insert(seed.uri.clone());
    let mut seen_song = HashSet::from([key(seed)]);
    let mut out: Vec<Track> = Vec::new();
    for s in &mut sources {
        s.reverse(); // for pop()
    }
    let mut skipped: Vec<Track> = Vec::new();
    while out.len() < max {
        let mut took = false;
        for s in sources.iter_mut() {
            let Some(t) = s.pop() else { continue };
            took = true;
            if !t.playable() || t.uri.is_empty() || seen_uri.contains(&t.uri) || seen_song.contains(&key(&t)) {
                continue;
            }
            let last = out.last().or(Some(seed)).and_then(|l| l.artists.first()).map(|a| a.id.clone());
            if last.is_some() && t.artists.first().map(|a| a.id.clone()) == last {
                skipped.push(t);
                continue;
            }
            seen_uri.insert(t.uri.clone());
            seen_song.insert(key(&t));
            out.push(t);
            if out.len() >= max {
                break;
            }
        }
        if !took {
            break;
        }
    }
    // better than nothing
    for t in skipped {
        if out.len() >= max {
            break;
        }
        if seen_uri.insert(t.uri.clone()) && seen_song.insert(key(&t)) {
            out.push(t);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(uri: &str, name: &str, artist: &str) -> Track {
        Track {
            id: uri.into(),
            uri: format!("spotify:track:{uri}"),
            name: name.into(),
            duration_ms: 1000,
            artists: vec![ArtistRef { id: artist.into(), name: artist.into() }],
            kind: "track".into(),
            ..Default::default()
        }
    }

    #[test]
    fn mixes_sources() {
        let seed = t("s", "Seed", "A");
        let by_a = vec![t("a1", "One", "A"), t("a2", "Two", "A"), t("s", "Seed", "A")];
        let genre = vec![t("b1", "Three", "B"), t("c1", "Four", "C"), t("a3", "two", "A")];
        let out = mix(&seed, vec![by_a, genre], &HashSet::from(["spotify:track:c1".to_string()]), 10);
        let uris: Vec<&str> = out.iter().map(|t| t.id.as_str()).collect();
        // "two" is a repeat, and A only follows A when nothing else is left
        assert_eq!(uris, ["b1", "a2", "a1"]);
        for w in out.windows(2).take(1) {
            assert_ne!(w[0].artists[0].id, w[1].artists[0].id);
        }
    }

    #[test]
    fn stops_at_max() {
        let seed = t("s", "Seed", "Z");
        let many: Vec<Track> = (0..30).map(|i| t(&format!("x{i}"), &format!("Song {i}"), &format!("R{i}"))).collect();
        assert_eq!(mix(&seed, vec![many], &HashSet::new(), 5).len(), 5);
        assert!(mix(&seed, vec![vec![]], &HashSet::new(), 5).is_empty());
    }
}
