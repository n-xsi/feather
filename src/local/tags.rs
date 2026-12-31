//! What a music file says about itself: its tags and cover.

use super::PREFIX;
use crate::{
    config,
    model::{Album, ArtistRef, Image, Track},
};
use lofty::prelude::*;
use std::{
    fs,
    hash::{DefaultHasher, Hash as _, Hasher as _},
    path::Path,
};

#[derive(Default)]
struct Tags {
    title: String,
    artist: String,
    album: String,
    duration_ms: u64,
    /// Address of the cover, once it's saved where the art loader can read it.
    cover: Option<String>,
}

impl Tags {
    fn read(path: &Path) -> Self {
        let mut tags = Tags::default();
        let file = match lofty::read_from_path(path) {
            Ok(f) => f,
            Err(e) => {
                log::debug!("tags of {}: {e}", path.display());
                return tags;
            }
        };
        tags.duration_ms = file.properties().duration().as_millis() as u64;
        if let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) {
            tags.title = tag.title().map(|s| s.into_owned()).unwrap_or_default();
            tags.artist = tag.artist().map(|s| s.into_owned()).unwrap_or_default();
            tags.album = tag.album().map(|s| s.into_owned()).unwrap_or_default();
            tags.cover = tag.pictures().first().and_then(|p| save_art(path, p.data()));
        }
        tags
    }
}

/// A track from a file's tags, falling back to its file name.
pub fn read_track(path: &Path) -> Track {
    let tags = Tags::read(path);
    let file_name = || path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let mut artists: Vec<ArtistRef> =
        tags.artist.split(['/', ';']).map(str::trim).filter(|a| !a.is_empty()).map(artist).collect();
    if artists.is_empty() {
        artists.push(artist("Unknown artist"));
    }
    let cover = tags.cover.or_else(|| folder_art(path));
    Track {
        uri: format!("{PREFIX}{}", path.display()),
        name: if tags.title.trim().is_empty() { file_name() } else { tags.title },
        duration_ms: tags.duration_ms,
        artists,
        album: Some(Album {
            name: tags.album,
            images: cover.map(|url| Image { url, width: 640 }).into_iter().collect(),
            ..Default::default()
        }),
        kind: "track".into(),
        ..Default::default()
    }
}

fn artist(name: &str) -> ArtistRef {
    ArtistRef { id: String::new(), name: name.to_owned() }
}

fn file_url(p: &Path) -> String {
    format!("file://{}", p.display().to_string().replace('\\', "/"))
}

/// Saves a file's embedded cover so the art loader can show it.
fn save_art(path: &Path, bytes: &[u8]) -> Option<String> {
    let mut h = DefaultHasher::new();
    path.hash(&mut h);
    let dir = config::cache_root().join("local-art");
    let _ = fs::create_dir_all(&dir);
    let out = dir.join(format!("{:016x}.img", h.finish()));
    fs::write(&out, bytes).ok()?;
    Some(file_url(&out))
}

/// cover.jpg / folder.jpg next to the file.
fn folder_art(p: &Path) -> Option<String> {
    let dir = p.parent()?;
    ["cover.jpg", "cover.png", "folder.jpg", "folder.png", "front.jpg", "front.png", "album.jpg"]
        .iter()
        .map(|n| dir.join(n))
        .find(|f| f.is_file())
        .map(|f| file_url(&f))
}
