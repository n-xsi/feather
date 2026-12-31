//! What's known about things, by their key or id.

use crate::ui::prelude::*;

impl App {
    /// If this is the song on now: whether it's playing.
    pub fn on_now(&self, t: &Track) -> Option<bool> {
        let now = self.pb.track.as_ref()?;
        (now.uri == t.uri).then_some(self.pb.playing)
    }

    /// Whether what's playing was started from this list.
    pub fn is_ctx(&self, key: &str) -> bool {
        self.pb.context.as_deref() == Some(key)
    }

    /// The songs of a list, if it's loaded.
    pub fn tracks_for(&self, key: &str) -> Option<Vec<Track>> {
        if key.starts_with("artist:") {
            return self.artists.pages.get(key).map(|a| a.top.clone());
        }
        self.colls.get(key).map(|c| c.tracks.clone())
    }

    /// One of the playlists in the library.
    pub fn playlist(&self, id: &str) -> Option<&Playlist> {
        self.library.playlists.iter().find(|p| p.id == id)
    }

    /// Whether the signed-in user may change this playlist's songs.
    pub fn can_edit(&self, id: &str) -> bool {
        let me = self.me.as_ref().map_or("", |m| m.id.as_str());
        self.library.playlists.iter().any(|p| p.id == id && p.editable_by(me))
    }

    /// What the list with this key is called, or nothing if that isn't known.
    pub fn context_title(&self, key: &str) -> String {
        match key {
            "liked" => return "Liked Songs".into(),
            "history" => return "Recently played".into(),
            _ => {}
        }
        if let Some(c) = self.colls.get(key) {
            return c.title.clone();
        }
        if let Some(p) = key.strip_prefix("playlist:").and_then(|id| self.playlist(id)) {
            return p.name.clone();
        }
        self.artists.pages.get(key).map(|a| a.artist.name.clone()).unwrap_or_default()
    }
}
