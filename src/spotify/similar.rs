//! Songs to go on with when the music ends. Spotify has them if that's connected (`desktop`). If
//! not, they're from public playlists with the same artists. New developer apps can't use the
//! recommendation endpoints.

use super::api::{Api, urlencode};
use crate::{
    lineup::Seed,
    model::{self, ArtistRef, Playlist, Seen, SongKey, Track, fold, song_key},
};
use anyhow::anyhow;
use futures_util::{StreamExt as _, future::join_all, stream};
use std::{
    collections::{HashMap, HashSet},
    time::Duration,
};

const BATCH: usize = 20;
const PLAYLISTS: usize = 12;
const PER_ARTIST: usize = 3;
/// Songs by others between two by the same artist, if there are enough
const GAP: usize = 4;
/// Before we do without Spotify's own
const PATIENCE: Duration = Duration::from_secs(12);

impl Api {
    /// The most similar first. Empty if nothing was found.
    pub async fn similar(&self, seed: Seed) -> Vec<Track> {
        let new = |found: Vec<Track>| -> Vec<Track> {
            let mut had = seed.had.clone();
            found.into_iter().filter(|t| t.playable() && had.insert(t)).take(BATCH).collect()
        };
        let mut songs = Vec::new();
        if self.desktop.connected().await {
            songs = new(self.similar_from_spotify(&seed).await);
        }
        if songs.is_empty() {
            songs = new(self.similar_from_playlists(&seed.artists, &seed.had).await);
            log::info!("similar songs: {} from playlists", songs.len());
        }
        if songs.is_empty() {
            let by = join_all(seed.artists.iter().map(|a| self.songs_by(a))).await;
            songs = new(by.concat());
            log::info!("similar songs: {} by the same artist", songs.len());
        }
        songs
    }

    async fn similar_from_spotify(&self, seed: &Seed) -> Vec<Track> {
        let found = tokio::time::timeout(PATIENCE, self.desktop.similar(seed)).await;
        self.check_desktop().await;
        found.unwrap_or_else(|_| Err(anyhow!("no answer"))).unwrap_or_else(|e| {
            log::warn!("similar songs from Spotify: {e:#}");
            Vec::new()
        })
    }

    async fn similar_from_playlists(&self, artists: &[ArtistRef], had: &Seen) -> Vec<Track> {
        let searches = match artists {
            [one] => vec![format!("{} radio", one.name), format!("{} mix", one.name)],
            some => some.iter().map(|a| format!("{} radio", a.name)).collect(),
        };
        let found = join_all(searches.iter().map(|q| self.find_playlists(q))).await;
        let mut seen = HashSet::new();
        let mut ids: Vec<String> = in_turn(found).into_iter().filter(|id| seen.insert(id.clone())).collect();
        ids.truncate(PLAYLISTS);
        // two at once, so pages don't have to wait for these
        let asked: Vec<_> = ids.iter().map(|id| self.start_of_playlist(id)).collect();
        rank(stream::iter(asked).buffered(2).collect().await, artists, had)
    }

    async fn find_playlists(&self, q: &str) -> Vec<String> {
        let found = self.get(&format!("/search?type=playlist&limit=10&q={}", urlencode(q))).await;
        let found = found.inspect_err(|e| log::warn!("looking for playlists: {e:#}")).unwrap_or_default();
        let lists = model::page::<Playlist>(&found["playlists"], None).items;
        // the Web API doesn't open Spotify's own
        lists.into_iter().map(|p| p.id).filter(|id| !id.is_empty() && !id.starts_with("37i9dQZ")).collect()
    }

    async fn start_of_playlist(&self, id: &str) -> Vec<Track> {
        let songs = self.get(&format!("/playlists/{id}/items?limit=50")).await;
        let songs = songs.inspect_err(|e| log::info!("skipping a playlist: {e:#}")).unwrap_or_default();
        let here = |e: &&serde_json::Value| ["item", "track"].iter().all(|k| e[*k]["is_playable"] != false);
        let songs = songs["items"].as_array().into_iter().flatten().filter(here);
        songs.filter_map(|e| model::entry(e, Some("track"))).collect()
    }
}

/// The first of each, then the second of each, ...
fn in_turn<T>(lists: Vec<Vec<T>>) -> Vec<T> {
    let mut lists: Vec<_> = lists.into_iter().map(Vec::into_iter).collect();
    let longest = lists.iter().map(|l| l.len()).max().unwrap_or(0);
    (0..longest).flat_map(|_| lists.iter_mut().filter_map(Iterator::next).collect::<Vec<_>>()).collect()
}

type Entry = (SongKey, Track);

/// Songs that share playlists with `artists`, the most common first
fn rank(lists: Vec<Vec<Track>>, artists: &[ArtistRef], had: &Seen) -> Vec<Track> {
    let ours: HashSet<String> = artists.iter().map(|a| fold(&a.name)).collect();
    let keyed = lists.into_iter().map(|l| l.into_iter().map(|t| (song_key(&t), t)).collect());
    let lists: Vec<Vec<Entry>> = keyed.filter(|l: &Vec<Entry>| l.iter().any(|(k, _)| ours.contains(&k.1))).collect();
    let scores = scores(&lists, &ours);

    let mut had = had.clone();
    let mut songs = in_turn(lists.iter().map(|l| l.iter().collect()).collect());
    songs.retain(|(_, t): &&Entry| t.playable() && had.insert(t));
    songs.sort_by(|(a, _), (b, _)| scores[b].total_cmp(&scores[a]));
    spread(songs, &ours)
}

/// By how many playlists have the song, and how many its artist. A playlist counts more if the
/// others have the same artists.
fn scores<'a>(lists: &'a [Vec<Entry>], ours: &HashSet<String>) -> HashMap<&'a SongKey, f32> {
    let artists_in = |l: &'a Vec<Entry>| l.iter().map(|(k, _)| &k.1).filter(|by| !ours.contains(*by)).collect();
    let artists: Vec<HashSet<&String>> = lists.iter().map(artists_in).collect();
    let common = |by: &&&String| artists.iter().filter(|a| a.contains(*by)).count() > 1;
    let weigh = |a: &HashSet<&String>| a.iter().filter(common).count() as f32 / a.len().max(1) as f32;

    let (mut songs, mut by_artist) = (HashMap::<_, f32>::new(), HashMap::<_, f32>::new());
    for (list, artists) in lists.iter().zip(&artists) {
        let weight = weigh(artists);
        for by in artists {
            *by_artist.entry(*by).or_default() += weight;
        }
        for song in list.iter().map(|(k, _)| k).collect::<HashSet<_>>() {
            *songs.entry(song).or_default() += weight;
        }
    }
    for (song, score) in &mut songs {
        // ours are in every playlist, that doesn't say much
        if let Some(by) = by_artist.get(&song.1) {
            *score = *score * 2.0 + by;
        }
    }
    songs
}

/// Not the same artist again right away
fn spread(mut left: Vec<&Entry>, ours: &HashSet<String>) -> Vec<Track> {
    let mut out: Vec<&Entry> = Vec::new();
    while out.len() < BATCH {
        let fits = |by: &String, gap: usize| {
            let lately = out.iter().rev().take(gap).any(|(k, _)| k.1 == *by);
            // one of ours is playing now
            let at_first = out.len() < gap && ours.contains(by);
            !lately && !at_first && out.iter().filter(|(k, _)| k.1 == *by).count() < PER_ARTIST
        };
        let next = [GAP, 1].into_iter().find_map(|gap| left.iter().position(|(k, _)| fits(&k.1, gap)));
        let Some(i) = next else { break };
        out.push(left.remove(i));
    }
    out.into_iter().map(|(_, t)| t.clone()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// "Title/Artist"
    fn songs(all: &[&str]) -> Vec<Track> {
        let one = |s: &&str| {
            let (name, artist) = s.split_once('/').unwrap();
            let artists = vec![ArtistRef { id: artist.into(), name: artist.into() }];
            Track { uri: format!("spotify:track:{s}"), name: name.into(), artists, ..Default::default() }
        };
        all.iter().map(one).collect()
    }

    fn ranked(lists: &[&[&str]], had: &[&str]) -> Vec<String> {
        let by = [ArtistRef { id: String::new(), name: "Ours".into() }];
        let lists = lists.iter().map(|l| songs(l)).collect();
        let out = rank(lists, &by, &songs(had).iter().collect());
        out.iter().map(|t| format!("{}/{}", t.name, t.artists[0].name)).collect()
    }

    #[test]
    fn common_ones_first() {
        let lists: [&[&str]; 4] = [
            &["x/Ours", "odd/Odd", "b/B", "a/A"],
            &["a/A", "c/C", "had/H", "x/Ours"],
            &["y/Ours", "b/B", "a - Live/A", "c2/C"],
            // none of ours in it
            &["pop/Pop", "odd/Odd", "b/B"],
        ];
        let out = ranked(&lists, &["had/H", "x/Ours"]);
        // "c" is better than "odd", but there was one by C just before
        assert_eq!(out, ["a/A", "b/B", "c2/C", "odd/Odd", "y/Ours", "c/C"]);
    }

    #[test]
    fn spreads_artists() {
        let many: Vec<String> =
            (0..60).map(|n| format!("{n}/{}", ["A", "B", "C", "D", "E", "F", "G", "H", "Ours"][n % 9])).collect();
        let many: Vec<&str> = many.iter().map(String::as_str).collect();
        let out = ranked(&[&many, &many], &[]);
        assert_eq!(out.len(), BATCH);
        let by: Vec<&str> = out.iter().map(|s| s.split_once('/').unwrap().1).collect();
        assert!(by[..GAP].iter().all(|a| *a != "Ours"), "starts with another artist: {by:?}");
        for a in &by {
            assert!(by.iter().filter(|b| *b == a).count() <= PER_ARTIST);
        }
        assert!(by.windows(2).all(|w| w[0] != w[1]), "{by:?}");
        // one artist alone isn't similar to itself
        assert!(ranked(&[&["1/Ours", "2/Ours"]], &[]).is_empty());
    }

    #[test]
    fn takes_turns() {
        assert_eq!(in_turn(vec![vec![1, 2, 3], vec![], vec![4], vec![5, 6]]), [1, 4, 5, 2, 6, 3]);
    }
}
