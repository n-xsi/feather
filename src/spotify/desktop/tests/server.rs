//! Made-up answers in the format of Spotify's services

use super::super::{
    lists::{LISTS, attr},
    metadata::{ALBUM, ARTIST, METADATA, REPUTATION, TRACK, VISUAL_IDENTITY},
    search::SEARCH,
    services::Desktop,
    shelves::{MADE_FOR_YOU, NEW_RELEASES},
    similar::{AUTOPLAY, MIX},
};
use crate::spotify::{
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

fn answer(path: &str, body: &[u8]) -> Option<Out> {
    if path.starts_with("/casita/v1/home/") {
        let page = Out::default()
            .msg(1, shelf("Jump back in", &["spotify:album:al1", "spotify:artist:ar1", "spotify:nonsense:x"]))
            .msg(1, shelf("", &["spotify:album:al1"]))
            .msg(1, shelf("New for you", &["spotify:track:tr1", "spotify:playlist:gone"]));
        return Some(Out::default().msg(1, page));
    }
    if path == AUTOPLAY {
        let (from, recent) = (Msg(body).text(1), Msg(body).all_bytes(2).count());
        let uris: &[&str] = match from.as_str() {
            "spotify:album:al1" if recent == 2 => &["spotify:track:tr1", "spotify:delimiter", "spotify:track:tr3"],
            "spotify:track:tr2" => &["spotify:track:tr4"],
            "spotify:artist:ar1" => &[],
            // no content
            _ => return Some(Out::default()),
        };
        let tracks: Vec<_> = uris.iter().map(|u| json!({ "uri": u, "uid": "", "metadata": {} })).collect();
        let station = json!({ "uri": "spotify:station:x", "pages": [{ "tracks": tracks }, {}], "loading": false });
        return Some(Out(station.to_string().into_bytes()));
    }
    if let Some(song) = path.strip_prefix(MIX) {
        let list = if song.starts_with("/spotify:track:tr5?") { r#"{"uri":"spotify:playlist:mix1"}"# } else { "" };
        return Some(Out(format!(r#"{{"total":1,"mediaItems":[{list}]}}"#).into_bytes()));
    }
    if let Some(query) = path.strip_prefix(SEARCH) {
        let hit = |uri: &str, name: &str, image: &str, about: Out| {
            Out::default().msg(1, Out::default().text(1, uri).text(2, name).text(3, image).msg(7, about))
        };
        if !query.starts_with("?query=new%20music%20%26%20friday&entity_types=playlist&") {
            return Some(Out::default());
        }
        let mosaic = format!("spotify:mosaic{}", format!(":{}", "c".repeat(40)).repeat(4));
        let hits = [
            hit("spotify:playlist:nmf", "New Music Friday", "https://example.org/n.jpg", Out::default().int(2, 1)),
            hit("spotify:album:al1", "New Music Friday", "", Out::default()),
            hit("spotify:playlist:copy", "new music friday", &mosaic, Out::default().int(3, 90).text(5, "Nova")),
        ];
        return Some(Out(hits.into_iter().flat_map(|h| h.0).collect()));
    }
    if path == LISTS {
        let one = |uri: &str| match uri {
            MADE_FOR_YOU => list("Made For You", "spotify", &["spotify:section:a", "spotify:section:b"]),
            NEW_RELEASES => list("New Releases", "spotify", &["spotify:section:c", "spotify:section:d"]),
            "spotify:section:c" => list("", "spotify", &["spotify:playlist:nmf", "spotify:playlist:mix2"]),
            "spotify:section:d" => list("Hand-picked", "spotify", &["spotify:album:al2"]),
            "spotify:playlist:nmf" => list("New Music Friday", "spotify", &["spotify:track:tr1"]),
            "spotify:user:me%201:rootlist" => list(
                "",
                "",
                &[
                    "spotify:playlist:a",
                    "spotify:start-group:1:Folder",
                    "spotify:playlist:nmf",
                    "spotify:playlist:gone",
                    "spotify:end-group:1",
                    "spotify:playlist:b",
                    "spotify:playlist:mix2",
                ],
            ),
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

/// Fake services. `fail` answers everything with an error.
pub async fn serve(fail: bool) -> String {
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

pub fn connected_to(hosts: Vec<String>) -> Desktop {
    Desktop::with(Login::for_test("test"), hosts)
}
