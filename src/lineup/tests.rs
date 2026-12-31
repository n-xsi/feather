//! What plays next, and what the player is told of it.

use super::{sync::WINDOW, *};
use crate::model::Track;

fn t(n: usize) -> Track {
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
fn uris(l: &Lineup) -> Vec<String> {
    l.upcoming().map(|t| t.uri.clone()).collect()
}
fn send(l: &mut Lineup, cur: &Track) {
    let u = l.uris_from(cur);
    l.sent(u);
}

#[test]
fn plays_in_order_from_target() {
    let mut l = Lineup::default();
    let ts = list(5);
    l.start("playlist:x", &ts, &ts[2], false, false);
    assert_eq!(uris(&l), vec!["spotify:track:3", "spotify:track:4"]);
}

#[test]
fn shuffle_differs_between_runs_and_keeps_target_first() {
    let ts = list(60);
    let mut orders = HashSet::new();
    for _ in 0..5 {
        let mut l = Lineup::default();
        l.start("liked", &ts, &ts[7], true, false);
        let cur = l.seq[0].clone();
        assert_eq!(cur.uri, ts[7].uri);
        assert_eq!(l.upcoming().count(), 59);
        orders.insert(uris(&l));
    }
    assert!(orders.len() > 1, "shuffle produced the same order every time");
}

#[test]
fn radio_has_nothing_queued_after_it() {
    let mut l = Lineup::default();
    let ts = list(6);
    l.start("search", &ts, &ts[3], true, true);
    assert_eq!(l.upcoming().count(), 0);
    send(&mut l, &ts[3]);
    assert!(!l.needs_sync());
}

#[test]
fn queue_plays_first_then_continues_the_list() {
    let mut l = Lineup::default();
    let ts = list(5);
    l.start("album:a", &ts, &ts[0], false, false);
    send(&mut l, &ts[0]);
    l.add(t(100));
    assert!(l.needs_sync(), "an added track must be sent to Spotify");
    send(&mut l, &ts[0]);
    assert!(!l.needs_sync());
    assert_eq!(l.on_track("spotify:track:100"), Change::Followed);
    assert!(l.queue.is_empty());
    assert_eq!(l.on_track("spotify:track:1"), Change::Followed);
    assert_eq!(l.rest().first().map(|t| t.uri.as_str()), Some("spotify:track:2"));
}

#[test]
fn removing_and_clearing_queue_needs_sync() {
    let mut l = Lineup::default();
    let ts = list(4);
    l.start("album:a", &ts, &ts[0], false, false);
    l.add(t(100));
    l.add(t(101));
    send(&mut l, &ts[0]);
    l.remove(0);
    assert!(l.needs_sync());
    send(&mut l, &ts[0]);
    l.clear();
    assert!(l.needs_sync());
}

#[test]
fn advance_and_jumps() {
    let mut l = Lineup::default();
    let ts = list(6);
    l.start("album:a", &ts, &ts[0], false, false);
    l.add(t(100));
    assert_eq!(l.advance().unwrap().uri, "spotify:track:100");
    assert_eq!(l.advance().unwrap().uri, "spotify:track:1");
    assert_eq!(l.jump_rest(2).unwrap().uri, "spotify:track:4");
    assert_eq!(l.back().unwrap().uri, "spotify:track:3");
}

#[test]
fn foreign_tracks_are_reported() {
    let mut l = Lineup::default();
    let ts = list(3);
    l.start("album:a", &ts, &ts[0], false, false);
    send(&mut l, &ts[0]);
    assert_eq!(l.on_track("spotify:track:999"), Change::Foreign);
}

#[test]
fn shuffle_toggle_keeps_current_and_unshuffle_restores_order() {
    let mut l = Lineup::default();
    let ts = list(20);
    l.start("playlist:p", &ts, &ts[5], false, false);
    l.set_shuffle(true);
    assert_eq!(l.seq[l.pos].uri, ts[5].uri);
    assert_eq!(l.rest().len(), 19);
    l.set_shuffle(false);
    assert_eq!(l.seq[l.pos].uri, ts[5].uri);
    assert_eq!(l.rest().first().unwrap().uri, ts[6].uri);
}

#[test]
fn long_lists_are_sent_in_windows() {
    let mut l = Lineup::default();
    let ts = list(WINDOW + 50);
    l.start("liked", &ts, &ts[0], false, false);
    send(&mut l, &ts[0]);
    assert_eq!(l.sent.len(), WINDOW);
    for t in &ts[1..WINDOW - 2] {
        l.on_track(&t.uri);
    }
    assert!(l.needs_sync(), "window nearly used up, more to send");
}
