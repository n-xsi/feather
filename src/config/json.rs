//! Cached answers, so pages have something to show right away.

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
    // a crash can't leave half a file this way
    let new = path(key, "tmp");
    if fs::write(&new, json).is_ok() {
        let _ = fs::rename(new, path(key, "json"));
    }
}

pub fn load_json<T: DeserializeOwned>(key: &str) -> Option<T> {
    serde_json::from_slice(&fs::read(path(key, "json")).ok()?).ok()
}

/// Keeps the age, so adding to an entry doesn't make it look fresh.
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

pub fn json_age(key: &str) -> Option<Duration> {
    fs::metadata(path(key, "json")).ok()?.modified().ok()?.elapsed().ok()
}
