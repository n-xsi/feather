mod server;

use super::{
    Card, metadata::base62, pictures::picture_url, search::random_uuid, services::api_hosts, shelves::heading,
    similar::songs_in,
};
use crate::{
    lineup::Seed,
    model::{Playlist, Track, pick_image},
    spotify::{
        Collection,
        desktop::merge,
        proto::{Msg, Out},
    },
};
use serde_json::json;
use server::{connected_to, serve};

#[tokio::test]
async fn home_shelves() {
    // the first one is down
    let d = connected_to(vec![serve(true).await, serve(false).await]);
    let shelves = d.shelves().await.unwrap();
    let titles: Vec<&str> = shelves.iter().map(|s| s.title.as_str()).collect();
    // no untitled one, and only one "Jump back in"
    assert_eq!(titles, ["Jump back in", "New music", "Hand-picked", "New for you", "Your mixes"]);
    let keys = |i: usize| shelves[i].cards.iter().map(|c: &Card| c.key.as_str()).collect::<Vec<_>>();
    assert_eq!(keys(0), ["album:al1", "artist:ar1"]);
    assert_eq!(keys(1), ["playlist:nmf", "playlist:mix2"]);
    assert_eq!(keys(3), ["track:tr1"]);
    assert_eq!(keys(4), ["playlist:mix1", "playlist:mix2"]);
    let al = &shelves[0].cards[0];
    assert_eq!((al.title.as_str(), al.subtitle.as_str()), ("First Light", "Single by Nova Lane"));
    assert_eq!(al.image.as_deref(), Some(format!("https://i.scdn.co/image/{}", "03".repeat(20)).as_str()));
    assert_eq!(shelves[4].cards[0].subtitle, "Playlist by Spotify");
    assert_eq!(shelves[4].cards[1].subtitle, "Playlist");
    let t = shelves[3].cards[0].track.as_ref().unwrap();
    assert_eq!((t.uri.as_str(), t.duration_ms), ("spotify:track:tr1", 181_000));
    assert_eq!(t.album.as_ref().unwrap().release_date, "2024-03");
}

#[tokio::test]
async fn playlist_and_artist() {
    let d = connected_to(vec![serve(false).await]);
    let c = d.playlist("mix1", None).await.unwrap();
    assert_eq!((c.title.as_str(), c.owner.as_str(), c.snapshot.as_str()), ("Daily Mix 1", "Spotify", "0102"));
    // a song that's in it twice stays twice
    let songs: Vec<&str> = c.tracks.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(songs, ["tr1", "tr2", "tr1"]);
    assert!(c.complete && c.image.is_some());
    // unchanged, so it's the old copy
    let known = Collection { title: "from before".into(), ..c };
    assert_eq!(d.playlist("mix1", Some(known)).await.unwrap().title, "from before");
    let gone = d.playlist("gone", None).await.err().unwrap();
    assert!(gone.to_string().starts_with("404"));

    let a = d.artist("ar1").await.unwrap();
    assert_eq!(a.banner, Some(format!("https://i.scdn.co/image/{}", "b".repeat(40))));
    assert_eq!((a.followers, a.monthly_listeners), (1200, 34_000));
    assert!(d.call("/color-lyrics/v3/track/tr1", None).await.unwrap().is_none());
}

fn named(ids: &[&str]) -> Vec<Playlist> {
    ids.iter().map(|id| Playlist { id: id.to_string(), name: id.to_string(), ..Default::default() }).collect()
}

fn ids_of(all: &[Playlist]) -> Vec<&str> {
    all.iter().map(|p| p.id.as_str()).collect()
}

#[tokio::test]
async fn library() {
    let d = connected_to(vec![serve(false).await]);
    let all = d.library("me 1", named(&["a", "b"])).await.unwrap();
    assert_eq!(ids_of(&all), ["a", "nmf", "b", "mix2"]);
    let p = &all[1];
    assert_eq!((p.name.as_str(), p.uri.as_str()), ("New Music Friday", "spotify:playlist:nmf"));
    assert_eq!((p.owner.id.as_str(), p.owner.display_name.as_str()), ("spotify", "Spotify"));
    assert_eq!(pick_image(&p.images, 64).as_deref(), Some("https://example.org/p.jpg"));
    assert!(p.snapshot_id.is_empty() && !p.editable_by("me 1"));
    assert!(d.library("someone else", named(&["a"])).await.is_err());

    // from last time, and "new" and "b" have changed since
    let order = ["a", "nmf", "b", "mix2"].map(String::from);
    assert_eq!(ids_of(&merge(named(&["new", "a"]), named(&["nmf", "mix2"]), &order)), ["new", "a", "nmf", "mix2"]);
    assert_eq!(ids_of(&merge(Vec::new(), named(&["mix2", "nmf"]), &order)), ["nmf", "mix2"]);
    assert_eq!(ids_of(&merge(named(&["a", "b"]), Vec::new(), &order)), ["a", "b"]);
}

#[tokio::test]
async fn playlist_search() {
    let d = connected_to(vec![serve(false).await]);
    let found = d.find_playlists("new music & friday").await.unwrap();
    assert_eq!(ids_of(&found), ["nmf", "copy"]);
    let by: Vec<&str> = found.iter().map(|p| p.owner.display_name.as_str()).collect();
    assert_eq!(by, ["Spotify", "Nova"]);
    assert_eq!(pick_image(&found[0].images, 300).as_deref(), Some("https://example.org/n.jpg"));
    assert!(pick_image(&found[1].images, 300).unwrap().starts_with("https://mosaic.scdn.co/640/"));
    assert!(d.find_playlists("nothing").await.unwrap().is_empty());
    assert!(connected_to(vec![serve(true).await]).find_playlists("new").await.is_err());

    let (a, b) = (random_uuid(), random_uuid());
    assert_ne!(a, b);
    let parts: Vec<&str> = a.split('-').collect();
    assert_eq!(parts.iter().map(|p| p.len()).collect::<Vec<_>>(), [8, 4, 4, 4, 12]);
    assert!(parts[2].starts_with('4') && "89ab".contains(&parts[3][..1]) && !a.contains(|c: char| c.is_uppercase()));
}

#[tokio::test]
async fn similar_songs() {
    let d = connected_to(vec![serve(false).await]);
    let find = async |origin: &str, recent: &[&str]| {
        let recent: Vec<String> = recent.iter().map(|id| format!("spotify:track:{id}")).collect();
        let had =
            recent.iter().map(|u| Track { uri: u.clone(), name: u.clone(), ..Default::default() }).collect::<Vec<_>>();
        let seed = Seed { origin: origin.into(), artists: Vec::new(), recent, had: had.iter().collect() };
        d.similar(&seed).await.unwrap().into_iter().map(|t| t.id).collect::<Vec<_>>()
    };
    assert_eq!(find("spotify:album:al1", &["tr2", "tr1"]).await, ["tr3"]);
    // nothing for the artist, so it's the last song, then a mix
    assert_eq!(find("spotify:artist:ar1", &["tr1", "tr2"]).await, ["tr4"]);
    assert_eq!(find("spotify:artist:ar1", &["tr2", "tr5"]).await, ["tr1", "tr1"]);
    assert!(find("spotify:track:tr6", &["tr6"]).await.is_empty());
    assert!(find("spotify:track:tr6", &[]).await.is_empty());

    let page = |uri: &str| Out::default().msg(4, Out::default().text(1, uri));
    let station =
        Out::default().text(1, "spotify:station:x").msg(5, page("spotify:track:a")).msg(5, page("spotify:track:b"));
    assert_eq!(songs_in(&station.0), ["spotify:track:a", "spotify:track:b"]);
    assert!(songs_in(b"").is_empty() && songs_in(b"[]").is_empty());

    let d = connected_to(vec![serve(true).await]);
    let seed = Seed {
        origin: "spotify:track:a".into(),
        artists: Vec::new(),
        recent: vec!["spotify:track:a".into()],
        had: Default::default(),
    };
    assert!(d.similar(&seed).await.unwrap().is_empty(), "an error isn't the end, there are the playlists");
}

#[test]
fn ids() {
    let gid: Vec<u8> = (0..16)
        .map(|i| u8::from_str_radix(&"b39fe8081e1f4c54be38e8d6f9f12bb9"[i * 2..i * 2 + 2], 16).unwrap())
        .collect();
    assert_eq!(base62(&gid), "5sWHDYs0csV6RS48xBl0tH");
    assert_eq!(base62(&[0; 16]), "0".repeat(22));
    assert_eq!(base62(&[1, 2]), "");
}

#[test]
fn only_spotify_hosts() {
    let v = json!({"spclient": {"regional": ["gew4-spclient.spotify.com:443", "evil.example:443"],
        "global": ["spclient.wg.spotify.com:443", "x.spotify.com:80", "a/b.spotify.com:443", "evilspotify.com:443"]}});
    assert_eq!(api_hosts(&v), ["https://gew4-spclient.spotify.com", "https://spclient.wg.spotify.com"]);
    assert_eq!(api_hosts(&json!({"spclient": ["a.spotify.com:443"]})), ["https://a.spotify.com"]);
}

#[test]
fn pictures_and_titles() {
    let id = "0a".repeat(20);
    assert_eq!(picture_url(&format!("spotify:image:{id}")), Some(format!("https://i.scdn.co/image/{id}")));
    let m = format!("spotify:mosaic:{id}:{id}:{id}:{id}");
    assert_eq!(picture_url(&m), Some(format!("https://mosaic.scdn.co/640/{}", id.repeat(4))));
    for bad in ["spotify:image:../x", "http://example.org/a.jpg", "spotify:mosaic:1:2", ""] {
        assert_eq!(picture_url(bad), None, "{bad}");
    }
    let with = Out::default().text(1, "More like {0}").msg(2, Out::default().text(1, "Nova Lane"));
    assert_eq!(heading(Msg(&Out::default().msg(3, with).0)), "More like Nova Lane");
    assert_eq!(heading(Msg(&Out::default().msg(5, Out::default().text(1, "Today")).0)), "Today");
    assert_eq!(heading(Msg(&[])), "");
}
