pub fn urlencode(s: &str) -> String {
    let mut out = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(b as char),
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

pub fn uri_id(uri: &str) -> String {
    // can have a query, like `spotify:playlist:ID?sessionId=..&mode=enhanced`
    let id = uri.rsplit(':').next().unwrap_or("");
    id.split(['?', '#']).next().unwrap_or("").to_owned()
}

/// The Web API doesn't show the playlists Spotify made.
pub fn by_spotify(playlist_id: &str) -> bool {
    playlist_id.starts_with("37i9dQZ")
}

/// `spotify:album:ID` to `album:ID`
pub fn context_key(uri: &str) -> String {
    if uri.ends_with(":collection") || uri.contains(":collection:") {
        return "liked".into();
    }
    match uri.split(':').collect::<Vec<_>>().as_slice() {
        ["spotify", "playlist", id] => format!("playlist:{id}"),
        ["spotify", "album", id] => format!("album:{id}"),
        ["spotify", "artist", id] => format!("artist:{id}"),
        _ => uri.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uri_ids() {
        let enhanced = "spotify:playlist:0KKM40010KXCDqNsLu4DB6?sessionId=1&mode=enhanced";
        assert_eq!(uri_id(enhanced), "0KKM40010KXCDqNsLu4DB6");
        assert_eq!(uri_id("spotify:album:abc"), "abc");
    }
}
