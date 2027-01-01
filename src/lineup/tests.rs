use super::{sync::WINDOW, *};
use crate::model::Track;
use std::collections::HashSet;

pub fn t(n: usize) -> Track {
    Track {
        id: format!("{n}"),
        uri: format!("spotify:track:{n}"),
        name: format!("T{n}"),
        kind: "track".into(),
        ..Default::default()
    }
}
fn list(n: usize) -> Vec<Track> {
    (0..n).map(t).collect()
}
pub fn album(n: usize, from: usize) -> Lineup {
    let (mut l, ts) = (Lineup::default(), list(n));
    l.start("album:a", &ts, &ts[from], false, false);
    l
}
/// A single song, number 0
pub fn song() -> Lineup {
    let mut l = Lineup::default();
    l.start("search", &list(6), &t(0), true, true);
    l
}
pub fn send(l: &mut Lineup, cur: &Track) {
    let u = l.uris_from(cur);
    l.sent(u);
}
fn numbers<'a>(songs: impl IntoIterator<Item = &'a Track>) -> Vec<usize> {
    songs.into_iter().map(|t| t.id.parse().unwrap()).collect()
}
/// Queue, then the rest
pub fn coming(l: &Lineup) -> (Vec<usize>, Vec<usize>) {
    (numbers(&l.queue), numbers(l.rest()))
}

#[test]
fn plays_in_order() {
    assert_eq!(coming(&album(5, 2)), (vec![], vec![3, 4]));
}

#[test]
fn shuffle_is_random() {
    let ts = list(60);
    let mut orders = HashSet::new();
    for _ in 0..5 {
        let mut l = Lineup::default();
        l.start("liked", &ts, &ts[7], true, false);
        assert_eq!(l.seq[l.pos].uri, ts[7].uri);
        assert_eq!(l.rest().count(), 59);
        orders.insert(numbers(l.rest()));
    }
    assert!(orders.len() > 1, "shuffle produced the same order every time");
}

#[test]
fn queue_before_list() {
    let mut l = album(5, 0);
    send(&mut l, &t(0));
    l.add(t(100));
    assert!(l.needs_sync(), "an added track must be sent to Spotify");
    send(&mut l, &t(0));
    assert!(!l.needs_sync());
    assert!(l.on_track("spotify:track:100", false));
    assert!(l.queue.is_empty());
    assert!(l.on_track("spotify:track:1", false));
    assert_eq!(coming(&l).1, [2, 3, 4]);
}

#[test]
fn queue_edits_need_sync() {
    let mut l = album(4, 0);
    l.add(t(100));
    l.add(t(101));
    send(&mut l, &t(0));
    l.remove(0);
    assert!(l.needs_sync());
    send(&mut l, &t(0));
    l.clear();
    assert!(l.needs_sync());
}

#[test]
fn advance_and_jumps() {
    let mut l = album(6, 0);
    l.add(t(100));
    assert_eq!(l.advance().unwrap().uri, "spotify:track:100");
    assert_eq!(l.advance().unwrap().uri, "spotify:track:1");
    assert_eq!(l.jump_rest(2).unwrap().uri, "spotify:track:4");
    assert_eq!(l.back().unwrap().uri, "spotify:track:3");
}

#[test]
fn foreign_track() {
    let mut l = album(3, 0);
    send(&mut l, &t(0));
    assert!(!l.on_track("spotify:track:999", false));
}

#[test]
fn shuffle_and_back() {
    let mut l = album(20, 5);
    l.set_shuffle(true);
    assert_eq!(l.seq[l.pos].uri, t(5).uri);
    assert_eq!(l.rest().count(), 19);
    l.set_shuffle(false);
    assert_eq!(l.seq[l.pos].uri, t(5).uri);
    assert_eq!(coming(&l).1[0], 6);
}

#[test]
fn removed_songs_stay_away() {
    let mut l = album(6, 0);
    l.remove_rest(1);
    l.rest_to_queue(1);
    assert_eq!(coming(&l), (vec![3], vec![1, 4, 5]));
    l.set_shuffle(true);
    l.set_shuffle(false);
    assert_eq!(coming(&l), (vec![3], vec![1, 4, 5]));
}

#[test]
fn long_list_window() {
    let mut l = album(WINDOW + 50, 0);
    send(&mut l, &t(0));
    assert_eq!(l.sent.len(), WINDOW);
    for n in 1..WINDOW {
        assert!(!l.needs_sync());
        l.on_track(&t(n).uri, false);
    }
    assert!(l.needs_sync(), "window used up, more to send");
}

#[test]
fn repeat_starts_over() {
    let mut l = album(5, 2);
    l.add_similar(vec![t(20)]);
    l.set_repeat(true);
    assert!(!l.running_low());
    assert_eq!(coming(&l).1, [3, 4, 0, 1]);
    l.remove_rest(2);
    assert_eq!(coming(&l).1, [3, 4, 1]);
    assert_eq!(l.jump_rest(2).unwrap().id, "1");
    assert_eq!(coming(&l).1, [2, 3, 4]);
}

#[test]
fn spotify_repeats_too() {
    let mut l = album(3, 0);
    l.set_repeat(true);
    send(&mut l, &t(0));
    for n in [1, 2, 0, 1, 2, 0] {
        assert!(!l.needs_sync());
        l.on_track(&t(n).uri, false);
    }
}

#[test]
fn takes_over() {
    let mut l = song();
    l.add(t(8));
    l.add(t(9));
    l.release();
    l.take_over("playlist:p", t(1), &[t(7), t(8)], &[t(2), t(3)], false);
    assert_eq!(coming(&l), (vec![7, 8, 9], vec![2, 3]));
    assert!(l.started_from().is_none());
    l.take_over("", t(1), &[], &[t(2), t(3)], true);
    assert!(l.on_similar());
}

/// Like Spotify's player: what we sent, and a queue that goes first
struct Player {
    list: Vec<String>,
    at: usize,
    queue: Vec<String>,
    repeat: bool,
}

impl Player {
    /// The song, and whether it was in the queue
    fn next(&mut self) -> Option<(String, bool)> {
        if !self.queue.is_empty() {
            return Some((self.queue.remove(0), true));
        }
        self.at += 1;
        if self.repeat && self.at >= self.list.len() {
            self.at = 0;
        }
        Some((self.list.get(self.at)?.clone(), false))
    }
}

/// Whatever is changed while it plays, the next song is the one we show.
#[test]
fn plays_what_it_shows() {
    let mut x = 7_u64;
    let mut pick = |n: usize| {
        x = x.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        (x >> 33) as usize % n
    };
    for round in 0..3000 {
        let n = 1 + pick(8);
        let start = pick(n);
        let mut l = if pick(4) == 0 { song() } else { album(n, start) };
        let first = l.seq[l.pos].clone();
        // without the Web API it only gets the one song
        if pick(2) == 0 {
            send(&mut l, &first)
        } else {
            l.sent(vec![first.uri])
        }
        let mut player = Player { list: l.sent.clone(), at: 0, queue: Vec::new(), repeat: false };
        for step in 0..25 {
            match pick(14) {
                0 => l.add(t(100 + step)),
                1 => l.play_next(t(pick(n))),
                2 => l.remove(pick(3)),
                3 => l.remove_rest(pick(4)),
                4 => l.rest_to_queue(pick(4)),
                5 => l.move_to(pick(3), pick(3)),
                6 => l.set_shuffle(pick(2) == 0),
                7 => l.add_similar(vec![t(200 + step), t(201 + step)]),
                8 => {
                    player.repeat = !player.repeat;
                    l.set_repeat(player.repeat);
                }
                _ => {}
            }
            let next = l.next_song().cloned();
            let (queue, rest) = coming(&l);
            if let Some(shown) = queue.first().or(rest.first()) {
                assert_eq!(next.as_ref().unwrap().id, shown.to_string(), "round {round}");
            }
            // like backend/steering.rs
            if l.needs_sync() {
                let Some(t) = &next else { break };
                player.queue.push(t.uri.clone());
            }
            let played = player.next();
            assert_eq!(played.as_ref().map(|p| &p.0), next.as_ref().map(|t| &t.uri), "round {round}");
            let Some((uri, handed)) = played else { break };
            assert!(l.on_track(&uri, handed));
        }
    }
}
