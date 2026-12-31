//! Songs as Soloist describes them, which isn't how the Web API does.

use super::uri_id;
use crate::model::{Album, ArtistRef, Image, Track};
use serde_json::Value;

fn image(v: &Value) -> Option<Image> {
    let (url, width) = match v {
        Value::String(s) => (s.as_str(), 0),
        Value::Object(_) => (v["url"].as_str().or(v["uri"].as_str())?, v["width"].as_u64().unwrap_or(0) as u32),
        _ => return None,
    };
    let url = match url.strip_prefix("spotify:image:") {
        Some(id) => format!("https://i.scdn.co/image/{id}"),
        None => url.to_owned(),
    };
    if !url.starts_with("http") {
        return None;
    }
    let mut img = Image { url, width };
    if img.px() == 0 {
        // Sizes are named instead of given in pixels.
        img.width = match v["size"].as_str() {
            Some("small") => 64,
            Some("default" | "medium") => 300,
            Some("large") => 640,
            Some("xlarge") => 1000,
            _ => 0,
        };
    }
    Some(img)
}

fn name_of(v: &Value) -> String {
    v.pointer("/decorations/identity/name").or_else(|| v.get("name")).and_then(|n| n.as_str()).unwrap_or("").to_owned()
}

fn artist(v: &Value) -> ArtistRef {
    let v = v.get("entity").unwrap_or(v);
    ArtistRef { id: v["uri"].as_str().map(uri_id).unwrap_or_default(), name: name_of(v) }
}

/// The song in one of Soloist's messages.
pub fn track_of(v: &Value) -> Option<Track> {
    let v = v.get("item").filter(|i| i.is_object()).unwrap_or(v);
    let uri = v["uri"].as_str()?.to_owned();
    let more = &v["decorations"];
    let look = &more["visual_identity"];
    let images: Vec<Image> =
        look.get("cover").unwrap_or(&look["images"]).as_array().into_iter().flatten().filter_map(image).collect();
    let artists = more["creators"].as_array().into_iter().flatten().map(artist).filter(|a| !a.name.is_empty());
    let album = match more["parent"].get("entity").or(more.get("parent")) {
        Some(p) => {
            let uri = p["uri"].as_str().unwrap_or("").to_owned();
            Some(Album { id: uri_id(&uri), uri, name: name_of(p), images, ..Default::default() })
        }
        None if !images.is_empty() => Some(Album { images, ..Default::default() }),
        None => None,
    };
    Some(Track {
        id: uri_id(&uri),
        uri,
        name: name_of(v),
        duration_ms: more["playback"]["duration_ms"].as_u64().unwrap_or(0),
        artists: artists.collect(),
        album,
        kind: v["entity_type"].as_str().unwrap_or("track").to_owned(),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn named_sizes_become_widths() {
        let w = |v: Value| image(&v).map(|i| i.px());
        assert_eq!(w(json!({ "url": "https://x/a", "size": "small" })), Some(64));
        assert_eq!(w(json!({ "url": "https://x/a", "size": "default" })), Some(300));
        assert_eq!(w(json!({ "url": "https://x/a", "size": "large" })), Some(640));
        assert_eq!(w(json!({ "url": "https://x/a", "width": 500, "size": "small" })), Some(500));
        let cover = "https://i.scdn.co/image/ab67616d0000b2730123456789abcdef01234567";
        assert_eq!(w(json!({ "url": cover, "size": "xlarge" })), Some(640));
        assert_eq!(w(json!("spotify:image:ab67616d00004851aaaa")), Some(64));
    }

    // A song as Soloist describes it: covers smallest first, sizes named, no widths.
    #[test]
    fn songs_from_soloist_get_a_big_enough_cover() {
        for host in ["https://i.scdn.co/image/", "https://example.org/"] {
            let c = |code: &str, size: &str| json!({ "url": format!("{host}{code}0123456789abcdef01234567"), "size": size });
            let item = json!({ "item": { "uri": "spotify:track:abc", "decorations": { "visual_identity": {
                "cover": [c("ab67616d00004851", "small"), c("ab67616d00001e02", "default"),
                          c("ab67616d0000b273", "large"), c("ab67616d0000b274", "xlarge")]
            } } } });
            let t = track_of(&item).unwrap();
            let pick = |px| t.image(px).unwrap();
            assert!(pick(64).contains("ab67616d00004851"), "{host}");
            assert!(pick(224).contains("ab67616d00001e02"), "{host}");
            assert!(pick(560).contains("ab67616d0000b273"), "{host}");
        }
    }
}
