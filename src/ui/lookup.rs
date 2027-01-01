use crate::ui::prelude::*;

impl App {
    /// None if it's another song, else whether it's playing
    pub fn on_now(&self, t: &Track) -> Option<bool> {
        let now = self.pb.track.as_ref()?;
        (now.uri == t.uri).then_some(self.pb.playing)
    }

    /// Was the music started from this list?
    pub fn is_ctx(&self, key: &str) -> bool {
        self.pb.context.as_deref() == Some(key)
    }

    pub fn tracks_for(&self, key: &str) -> Option<Vec<Track>> {
        if key.starts_with("artist:") {
            return self.artists.pages.get(key).map(|a| a.top.clone());
        }
        self.colls.get(key).map(|c| c.tracks.clone())
    }

    pub fn playlist(&self, id: &str) -> Option<&Playlist> {
        self.library.playlists.iter().find(|p| p.id == id)
    }

    pub fn can_edit(&self, id: &str) -> bool {
        let me = self.me.as_ref().map_or("", |m| m.id.as_str());
        self.library.playlists.iter().any(|p| p.id == id && p.editable_by(me))
    }

    /// Empty if unknown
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
        if let Some(a) = self.artists.pages.get(key) {
            return a.artist.name.clone();
        }
        // maybe it's on the home page
        let jump = self.home.iter().flat_map(|h| &h.jump).find(|s| s.key == key).map(|s| &s.title);
        let card = || self.shelves.iter().flat_map(|s| &s.cards).find(|c| c.key == key).map(|c| &c.title);
        jump.or_else(card).cloned().unwrap_or_default()
    }
}
