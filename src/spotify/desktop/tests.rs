//! The services answered from this PC, with made-up data.

use super::{
    Card,
    lists::{LISTS, attr},
    metadata::{ALBUM, ARTIST, METADATA, REPUTATION, TRACK, VISUAL_IDENTITY, base62},
    pictures::picture_url,
    services::{Desktop, api_hosts},
    shelves::{MADE_FOR_YOU, heading},
};
use crate::spotify::{
    Collection,
    auth::Login,
    proto::{Msg, Out},
};
use serde_json::json;
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

fn pic(n: u8) -> Out {
    Out::default().bytes(1, &[n; 20]).int(2, 0)
}
fn gid(n: u8) -> [u8; 16] {
    let mut g = [0; 16];
    g[15] = n;
    g
}
fn artist(n: u8, name: &str) -> Out {
    Out::default().bytes(1, &gid(n)).text(2, name)
}
fn list(name: &str, owner: &str, items: &[&str]) -> Out {
    let a = Out::default().text(attr::NAME, name).text(attr::OWNER, owner);
    let a = a.msg(
        attr::PICTURES,
        Out::default().msg(1, Out::default().text(1, "default").text(2, "https://example.org/p.jpg")),
    );
    let e =
        items.iter().fold(Out::default().msg(1, a), |o, u| o.msg(2, Out::default().msg(2, Out::default().text(1, u))));
    Out::default().msg(1, e).msg(2, Out::default().bytes(7, &[1, 2]))
}
fn shelf(title: &str, items: &[&str]) -> Out {
    let items = items.iter().fold(Out::default(), |o, u| o.msg(1, Out::default().text(1, u)));
    let head = Out::default().msg(2, Out::default().text(1, title));
    Out::default().msg(3, Out::default().msg(1, head).msg(2, Out::default().msg(1, items)))
}

/// Answers one request the way Spotify's services would, from made-up data.
fn answer(path: &str, body: &[u8]) -> Option<Out> {
    if path.starts_with("/casita/v1/home/") {
        let page = Out::default()
            .msg(1, shelf("Jump back in", &["spotify:album:al1", "spotify:artist:ar1", "spotify:nonsense:x"]))
            .msg(1, shelf("", &["spotify:album:al1"]))
            .msg(1, shelf("New for you", &["spotify:track:tr1", "spotify:playlist:gone"]));
        return Some(Out::default().msg(1, page));
    }
    if path == LISTS {
        let one = |uri: &str| match uri {
            MADE_FOR_YOU => list("Made For You", "spotify", &["spotify:section:a", "spotify:section:b"]),
            "spotify:section:a" => list("Your mixes", "spotify", &["spotify:playlist:mix1", "spotify:playlist:mix2"]),
            "spotify:section:b" => list("jump back in", "spotify", &["spotify:playlist:mix1"]),
            "spotify:playlist:mix1" => {
                list("Daily Mix 1", "spotify", &["spotify:track:tr1", "spotify:track:tr2", "spotify:track:tr1"])
            }
            "spotify:playlist:mix2" => list("Daily Mix 2", "someone", &[]),
            _ => Out::default().msg(2, Out::default().msg(1, Out::default().text(6, "not found"))),
        };
        return Some(
            Msg(body).msgs(1).fold(Out::default(), |o, r| o.msg(1, one(&r.msg(1).unwrap_or_default().text(1)))),
        );
    }
    if path == METADATA {
        return Some(Msg(body).msgs(2).fold(Out::default(), |o, r| {
            let (uri, kind) = (r.text(1), r.msg(2).unwrap_or_default().int(1));
            let album = || {
                let date = Out::default().int(1, 2 * 2024).int(2, 2 * 3);
                let al = Out::default().bytes(1, &gid(7)).text(2, "First Light").msg(3, artist(9, "Nova Lane"));
                al.int(4, 2).msg(6, date).msg(9, pic(3))
            };
            let v = match kind as u32 {
                ARTIST => artist(9, "Nova Lane").msg(11, pic(1)),
                ALBUM => album(),
                TRACK => {
                    let t = Out::default().bytes(1, &gid(8)).text(2, &format!("Song {uri}")).msg(3, album());
                    t.msg(4, artist(9, "Nova Lane")).int(7, 2 * 181_000)
                }
                VISUAL_IDENTITY => {
                    let i = |size, id: &str| Out::default().msg(1, Out::default().text(1, id)).int(2, size);
                    let (s, l) =
                        (format!("spotify:image:{}", "a".repeat(40)), format!("spotify:image:{}", "b".repeat(40)));
                    Out::default().msg(6, Out::default().msg(1, i(1, &s)).msg(1, i(3, &l)))
                }
                REPUTATION => Out::default().int(1, 1200).int(4, 34_000),
                _ => Out::default(),
            };
            let entry = Out::default().text(2, &uri).msg(3, Out::default().text(1, "type").bytes(2, &v.0));
            o.msg(2, Out::default().int(2, kind).msg(3, entry))
        }));
    }
    None
}

/// A server on this PC standing in for Spotify's; returns its address. `fail` makes it answer
/// every request with an error.
async fn serve(fail: bool) -> String {
    let l = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
    let at = format!("http://{}", l.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut s, _)) = l.accept().await {
            tokio::spawn(async move {
                let mut got = Vec::new();
                let mut buf = [0; 4096];
                let (head, len) = loop {
                    let n = s.read(&mut buf).await.unwrap();
                    assert!(n > 0, "request ended early");
                    got.extend_from_slice(&buf[..n]);
                    if let Some(i) = got.windows(4).position(|w| w == b"\r\n\r\n") {
                        let head = String::from_utf8_lossy(&got[..i]).into_owned();
                        let len = head.lines().find_map(|l| {
                            let (k, v) = l.split_once(':')?;
                            k.eq_ignore_ascii_case("content-length").then(|| v.trim().parse::<usize>().ok())?
                        });
                        break (head, i + 4 + len.unwrap_or(0));
                    }
                };
                while got.len() < len {
                    let n = s.read(&mut buf).await.unwrap();
                    got.extend_from_slice(&buf[..n]);
                }
                assert!(head.to_lowercase().contains("authorization: bearer test"));
                let body = head.len() + 4;
                let path = head.split(' ').nth(1).unwrap_or("");
                let (code, out) = match answer(path, &got[body..]) {
                    _ if fail => ("503 Unavailable", Vec::new()),
                    Some(o) => ("200 OK", o.0),
                    None => ("404 Not Found", Vec::new()),
                };
                let head = format!("HTTP/1.1 {code}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", out.len());
                s.write_all(head.as_bytes()).await.unwrap();
                s.write_all(&out).await.unwrap();
            });
        }
    });
    at
}

fn connected_to(hosts: Vec<String>) -> Desktop {
    Desktop::with(Login::for_test("test"), hosts)
}

#[tokio::test]
async fn home_shelves_from_the_services() {
    // The first host is down: the next one is asked.
    let d = connected_to(vec![serve(true).await, serve(false).await]);
    let shelves = d.shelves().await.unwrap();
    let titles: Vec<&str> = shelves.iter().map(|s| s.title.as_str()).collect();
    // No untitled shelf, and no second "Jump back in" from the Made For You page.
    assert_eq!(titles, ["Jump back in", "New for you", "Your mixes"]);
    let keys = |i: usize| shelves[i].cards.iter().map(|c: &Card| c.key.as_str()).collect::<Vec<_>>();
    assert_eq!(keys(0), ["album:al1", "artist:ar1"]);
    assert_eq!(keys(1), ["track:tr1"]);
    assert_eq!(keys(2), ["playlist:mix1", "playlist:mix2"]);
    let al = &shelves[0].cards[0];
    assert_eq!((al.title.as_str(), al.subtitle.as_str()), ("First Light", "Single by Nova Lane"));
    assert_eq!(al.image.as_deref(), Some(format!("https://i.scdn.co/image/{}", "03".repeat(20)).as_str()));
    assert_eq!(shelves[2].cards[0].subtitle, "Playlist by Spotify");
    assert_eq!(shelves[2].cards[1].subtitle, "Playlist");
    let t = shelves[1].cards[0].track.as_ref().unwrap();
    assert_eq!((t.uri.as_str(), t.duration_ms), ("spotify:track:tr1", 181_000));
    assert_eq!(t.album.as_ref().unwrap().release_date, "2024-03");
}

#[tokio::test]
async fn playlists_and_artists_from_the_services() {
    let d = connected_to(vec![serve(false).await]);
    let c = d.playlist("mix1", None).await.unwrap();
    assert_eq!((c.title.as_str(), c.owner.as_str(), c.snapshot.as_str()), ("Daily Mix 1", "Spotify", "0102"));
    // A song that's on it twice stays twice.
    let songs: Vec<&str> = c.tracks.iter().map(|t| t.id.as_str()).collect();
    assert_eq!(songs, ["tr1", "tr2", "tr1"]);
    assert!(c.complete && c.image.is_some());
    // Unchanged since: the copy from before is used.
    let known = Collection { title: "from before".into(), ..c };
    assert_eq!(d.playlist("mix1", Some(known)).await.unwrap().title, "from before");
    let gone = d.playlist("gone", None).await.err().unwrap();
    assert!(gone.to_string().starts_with("404"));

    let a = d.artist("ar1").await.unwrap();
    assert_eq!(a.banner, Some(format!("https://i.scdn.co/image/{}", "b".repeat(40))));
    assert_eq!((a.followers, a.monthly_listeners), (1200, 34_000));
    assert!(d.call("/color-lyrics/v3/track/tr1", None).await.unwrap().is_none());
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
fn only_spotify_hosts_get_the_login() {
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
