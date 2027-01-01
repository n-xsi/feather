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

/// What the sidebar lists, besides pins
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

    /// None for everything
    pub fn kind(self) -> Option<LibKind> {
        match self {
            LibShow::Playlists => Some(LibKind::Playlist),
            LibShow::Albums => Some(LibKind::Album),
            LibShow::Artists => Some(LibKind::Artist),
            LibShow::All => None,
        }
    }
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct SidePrefs {
    pub collapsed: bool,
    pub compact: bool,
    pub sort: LibSort,
    pub show: LibShow,
    /// Keys
    pub pins: Vec<String>,
    /// Keys, newest first. For "Last played".
    pub recent: Vec<String>,
    /// None is the Music folder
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

    /// 0.5.6 and older also saved `kind`.
    #[test]
    fn loads_old_prefs() {
        let old = r#"{"collapsed": true, "compact": true, "sort": "Creator", "kind": "Album",
            "pins": ["playlist:a"], "recent": ["album:b", "liked"], "local_dirs": ["D:\\Music"]}"#;
        let p: SidePrefs = serde_json::from_str(old).unwrap();
        assert!(p.collapsed && p.compact && p.sort == LibSort::Creator && p.show == LibShow::Playlists);
        assert_eq!((p.pins, p.recent), (vec!["playlist:a".to_owned()], vec!["album:b".to_owned(), "liked".to_owned()]));
        assert_eq!(p.local_dirs, Some(vec!["D:\\Music".to_owned()]));
    }
}
