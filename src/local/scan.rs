//! Finding the music files in the user's folders.

use super::tags::read_track;
use crate::{clock, config, model::Track};
use serde::{Deserialize, Serialize};
use std::{
    collections::{HashMap, HashSet},
    fs::{self, DirEntry},
    path::{Path, PathBuf},
};

const EXTS: &[&str] = &["mp3", "flac", "m4a", "aac", "mp4", "ogg", "oga", "wav"];
const MAX_FILES: usize = 50_000;
/// How deep folders in folders are followed.
const MAX_DEPTH: u32 = 12;

/// Tags already read, by path, with the file's size and modified time when read.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Index {
    files: HashMap<String, (u64, u64, Track)>,
}

/// Every audio file under `dirs` (recursively), sorted by artist, album and title. Tags are
/// read only for files that are new or changed since the last scan.
pub fn scan(dirs: &[String]) -> Vec<Track> {
    // Tests use their own index, so they never touch the real one.
    let key = if cfg!(test) { "local-index-test" } else { "local-index-3" };
    let old: Index = config::load_json(key).unwrap_or_default();
    let mut index = Index::default();
    let mut out = Vec::new();
    for file in find_files(dirs) {
        let path = file.path();
        let meta = file.metadata().ok();
        let size = meta.as_ref().map_or(0, |m| m.len());
        let changed = meta.and_then(|m| m.modified().ok()).map_or(0, clock::unix_secs);
        let name = path.display().to_string();
        let t = match old.files.get(&name) {
            Some((c, s, t)) if *c == changed && *s == size => t.clone(),
            _ => read_track(&path),
        };
        index.files.insert(name, (changed, size, t.clone()));
        out.push(t);
    }
    config::save_json(key, &index);
    out.sort_by_cached_key(|t| {
        let album = t.album.as_ref().map(|a| a.name.to_lowercase()).unwrap_or_default();
        (t.artist_line().to_lowercase(), album, t.name.to_lowercase())
    });
    out
}

/// The audio files in these folders and the ones inside them, each once.
fn find_files(dirs: &[String]) -> Vec<DirEntry> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let mut folders: Vec<(PathBuf, u32)> = dirs.iter().map(|d| (PathBuf::from(d), 0)).collect();
    while let Some((folder, depth)) = folders.pop() {
        let Ok(entries) = fs::read_dir(&folder) else { continue };
        for e in entries.flatten() {
            let path = e.path();
            let Ok(kind) = e.file_type() else { continue };
            if kind.is_dir() {
                if depth < MAX_DEPTH {
                    folders.push((path, depth + 1));
                }
            } else if is_audio(&path) && out.len() < MAX_FILES && seen.insert(path.display().to_string().to_lowercase())
            {
                out.push(e);
            }
        }
    }
    out
}

fn is_audio(path: &Path) -> bool {
    path.extension().and_then(|x| x.to_str()).is_some_and(|x| EXTS.contains(&x.to_ascii_lowercase().as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local::{is_local, path_of};

    /// One second of silence as a 16-bit mono WAV.
    fn wav(path: &Path) {
        let rate = 8000u32;
        let data = vec![0u8; rate as usize * 2];
        let mut b = Vec::new();
        b.extend_from_slice(b"RIFF");
        b.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
        b.extend_from_slice(b"WAVEfmt ");
        b.extend_from_slice(&16u32.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&1u16.to_le_bytes());
        b.extend_from_slice(&rate.to_le_bytes());
        b.extend_from_slice(&(rate * 2).to_le_bytes());
        b.extend_from_slice(&2u16.to_le_bytes());
        b.extend_from_slice(&16u16.to_le_bytes());
        b.extend_from_slice(b"data");
        b.extend_from_slice(&(data.len() as u32).to_le_bytes());
        b.extend_from_slice(&data);
        std::fs::write(path, b).unwrap();
    }

    #[test]
    fn finds_reads_and_decodes_files() {
        let dir = std::env::temp_dir().join(format!("feather-local-test-{}", std::process::id()));
        let sub = dir.join("Album");
        std::fs::create_dir_all(&sub).unwrap();
        wav(&sub.join("First Song.wav"));
        std::fs::write(sub.join("notes.txt"), "not music").unwrap();
        let tracks: Vec<Track> = {
            let found = scan(&[dir.display().to_string()]);
            found.into_iter().filter(|t| t.uri.contains("feather-local-test")).collect()
        };
        assert_eq!(tracks.len(), 1);
        let t = &tracks[0];
        assert_eq!(t.name, "First Song");
        assert!(t.playable() && is_local(&t.uri));
        assert!((900..=1100).contains(&t.duration_ms), "duration {}", t.duration_ms);
        let path = path_of(&t.uri).unwrap();
        if let Err(e) = rodio::Decoder::try_from(std::fs::File::open(path).unwrap()) {
            panic!("decode: {e}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
