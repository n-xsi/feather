//! The user's choices for the sidebar.

use crate::config;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LibSort {
    #[default]
    Recent,
    Alpha,
    Creator,
}

impl LibSort {
    pub const ALL: [LibSort; 3] = [LibSort::Recent, LibSort::Alpha, LibSort::Creator];

    pub fn label(self) -> &'static str {
        match self {
            LibSort::Recent => "Last played",
            LibSort::Alpha => "Name",
            LibSort::Creator => "Artist or owner",
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LibKind {
    #[default]
    Playlist,
    Album,
    Artist,
}

/// What the sidebar lists under its navigation, besides what's pinned.
#[derive(Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum LibShow {
    #[default]
    Playlists,
    Albums,
    Artists,
    All,
}

impl LibShow {
    pub const ALL: [LibShow; 4] = [LibShow::Playlists, LibShow::Albums, LibShow::Artists, LibShow::All];

    pub fn label(self) -> &'static str {
        match self {
            LibShow::Playlists => "Playlists",
            LibShow::Albums => "Albums",
            LibShow::Artists => "Artists",
            LibShow::All => "Everything saved",
        }
    }

    /// The one kind it is, if it isn't everything.
    pub fn kind(self) -> Option<LibKind> {
        match self {
            LibShow::Playlists => Some(LibKind::Playlist),
            LibShow::Albums => Some(LibKind::Album),
            LibShow::Artists => Some(LibKind::Artist),
            LibShow::All => None,
        }
    }
}

/// Sidebar choices, kept between runs in the data folder.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SidePrefs {
    pub collapsed: bool,
    pub compact: bool,
    pub sort: LibSort,
    pub show: LibShow,
    /// Keys pinned to the top of the library.
    pub pins: Vec<String>,
    /// Keys of what was played, newest first (for "Last played").
    pub recent: Vec<String>,
    /// Folders searched for local music; none set means the Music folder.
    pub local_dirs: Option<Vec<String>>,
}

impl SidePrefs {
    fn path() -> PathBuf {
        config::data_dir().join("sidebar.json")
    }

    pub fn load() -> Self {
        std::fs::read(Self::path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }

    pub fn save(&self) {
        // Previews use sample data; never write it over the real choices.
        if config::is_preview() {
            return;
        }
        if let Ok(b) = serde_json::to_vec_pretty(self) {
            let _ = std::fs::write(Self::path(), b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Version 0.5.6 and older also kept which part of the library was shown, as `kind`.
    #[test]
    fn choices_saved_by_older_versions_still_load() {
        let old = r#"{"collapsed": true, "compact": true, "sort": "Creator", "kind": "Album",
            "pins": ["playlist:a"], "recent": ["album:b", "liked"], "local_dirs": ["D:\\Music"]}"#;
        let p: SidePrefs = serde_json::from_str(old).unwrap();
        assert!(p.collapsed && p.compact && p.sort == LibSort::Creator && p.show == LibShow::Playlists);
        assert_eq!((p.pins, p.recent), (vec!["playlist:a".to_owned()], vec!["album:b".to_owned(), "liked".to_owned()]));
        assert_eq!(p.local_dirs, Some(vec!["D:\\Music".to_owned()]));
    }
}
