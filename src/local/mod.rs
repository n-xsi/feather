//! Local files are normal `Track`s with the URI `resona-local:<path>`, so lists and the queue don't
//! have to care.

mod player;
mod scan;
mod tags;

pub use player::{Player, PlayerCmd};
pub use scan::scan;

use std::path::PathBuf;

/// Still the old name, it's in people's history.
pub const PREFIX: &str = "resona-local:";

pub fn is_local(uri: &str) -> bool {
    uri.starts_with(PREFIX)
}

pub fn path_of(uri: &str) -> Option<PathBuf> {
    uri.strip_prefix(PREFIX).map(PathBuf::from)
}

pub fn default_dirs() -> Vec<String> {
    dirs::audio_dir().map(|d| vec![d.display().to_string()]).unwrap_or_default()
}
