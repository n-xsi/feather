//! Answers from Spotify kept on disk, so pages open with what they showed last.

use super::json_dir;
use serde::{Serialize, de::DeserializeOwned};
use std::{
    fs::{self, File},
    path::PathBuf,
    time::Duration,
};

fn path(key: &str, extension: &str) -> PathBuf {
    let safe = |c: char| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '_' };
    let name: String = key.chars().map(safe).collect();
    json_dir().join(format!("{name}.{extension}"))
}

pub fn save_json<T: Serialize>(key: &str, value: &T) {
    let _ = fs::create_dir_all(json_dir());
    let Ok(json) = serde_json::to_vec(value) else { return };
    // Written beside it first, so the old one is never left half overwritten.
    let new = path(key, "tmp");
    if fs::write(&new, json).is_ok() {
        let _ = fs::rename(new, path(key, "json"));
    }
}

pub fn load_json<T: DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_slice(&fs::read(path(key, "json")).ok()?).ok()
}

/// Like `save_json`, but the entry keeps its age: for adding to it without making it fresh.
pub fn update_json<T: Serialize>(key: &str, value: &T) {
    let path = path(key, "json");
    let when = fs::metadata(&path).and_then(|m| m.modified());
    save_json(key, value);
    if let (Ok(t), Ok(f)) = (when, File::options().write(true).open(&path)) {
        let _ = f.set_modified(t);
    }
}

pub fn remove_json(key: &str) {
    let _ = fs::remove_file(path(key, "json"));
}

/// Age of a cached entry.
pub fn json_age(key: &str) -> Option<Duration> {
    fs::metadata(path(key, "json")).ok()?.modified().ok()?.elapsed().ok()
}
