//! The search page: what Spotify finds for the text in the page's top row.

use crate::ui::{keybinds::Action, prelude::*};

/// Space between kinds of results.
const SECTION: f32 = 34.0;

#[derive(Default)]
pub struct Search {
    pub text: String,
    /// What was last looked for.
    pub sent: String,
    /// When the text last changed, until it's looked for.
    pub edited: Option<Instant>,
    pub results: Option<SearchResults>,
    /// The field wants focus.
    pub focus: bool,
}

impl App {
    pub fn page_search(&mut self, ui: &mut Ui) {
        self.send_search(ui);
        if self.search.text.trim().is_empty() {
            let mut how = "Songs, artists, albums and playlists.".to_owned();
            if let Some(keys) = self.keybinds.get(Action::Search) {
                how += &format!(" {} brings you here from any page.", keys.text());
            }
            page_title(ui, "Search Spotify");
            quiet(ui, &how);
            return;
        }
        let Some(res) = self.search.results.take() else {
            section_head(ui, "Songs", None);
            return bone_rows(ui, 6);
        };
        if res.is_empty() {
            let what = format!("Nothing found for \"{}\"", res.query);
            empty(ui, &what, "Check the spelling, or try fewer words.");
        }
        if !res.tracks.is_empty() {
            section_head(ui, "Songs", None);
            let best = &res.tracks[..res.tracks.len().min(6)];
            self.track_list(ui, "search", best, ListOpts { album: true, art: true, ..Default::default() });
            ui.add_space(SECTION);
        }
        if !res.artists.is_empty() {
            self.rail_head(ui, "Artists", &res.query);
            self.artist_cards(ui, &res.artists);
            ui.add_space(SECTION);
        }
        if !res.albums.is_empty() {
            self.rail_head(ui, "Albums", &res.query);
            self.album_cards(ui, &res.albums);
            ui.add_space(SECTION);
        }
        if !res.playlists.is_empty() {
            self.rail_head(ui, "Playlists", &res.query);
            self.playlist_cards(ui, &res.playlists);
        }
        self.search.results = Some(res);
    }

    /// Look for what's typed, once there's a pause in the typing.
    fn send_search(&mut self, ui: &Ui) {
        let Some(edited) = self.search.edited else { return };
        if edited.elapsed() <= Duration::from_millis(350) {
            ui.ctx().request_repaint_after(Duration::from_millis(120));
            return;
        }
        self.search.edited = None;
        let text = self.search.text.trim();
        if !text.is_empty() && text != self.search.sent {
            self.search.sent = text.to_owned();
            self.be.send(Cmd::Search(self.search.sent.clone()));
        }
    }
}
