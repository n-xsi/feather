//! Music files on this PC: finding them, reading their tags, and playing them.
//!
//! Local tracks are ordinary `Track`s whose URI is `resona-local:<path>`, so they go through
//! the same lists, queue and controls as Spotify tracks; only the audio comes from here.

mod player;
mod scan;
mod tags;

pub use player::{Player, PlayerCmd};
pub use scan::scan;

use std::path::PathBuf;

/// It keeps the app's name from before 0.6.0, as people's listening history has it.
pub const PREFIX: &str = "resona-local:";

pub fn is_local(uri: &str) -> bool {
    uri.starts_with(PREFIX)
}

pub fn path_of(uri: &str) -> Option<PathBuf> {
    uri.strip_prefix(PREFIX).map(PathBuf::from)
}

/// The user's Music folder, the default place to look.
pub fn default_dirs() -> Vec<String> {
    dirs::audio_dir().map(|d| vec![d.display().to_string()]).unwrap_or_default()
}
