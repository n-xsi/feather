use super::{hero::Hero, home::SECTION};
use crate::ui::prelude::*;

/// Songs shown at first
const SONGS: usize = 5;

impl App {
    pub fn page_profile(&mut self, ui: &mut Ui) {
        self.profile_header(ui);
        ui.add_space(SECTION);

        let Some(home) = self.home.take() else { return };
        if !home.top_tracks.is_empty() {
            self.top_songs(ui, &home.top_tracks);
            ui.add_space(SECTION);
        }
        if !home.top_artists.is_empty() {
            self.home_section(ui, "Top artists", |s, ui| s.artist_cards(ui, &home.top_artists));
        }
        self.home = Some(home);
    }

    fn profile_header(&mut self, ui: &mut Ui) {
        let me = self.me.clone().unwrap_or_default();
        let photo = model::pick_image(&me.images, 640);
        let (playlists, more) = (self.library.playlists.len(), &self.library.more);
        let counts = [(playlists, "playlist"), (more.albums.len(), "album"), (more.artists.len(), "artist")];
        let counts = counts.into_iter().filter(|(n, _)| *n > 0).map(|(n, what)| plural(n, what));
        let facts = std::iter::once(me.plan()).filter(|p| !p.is_empty()).chain(counts).collect();
        let hero =
            Hero { name: me.name(), photo: photo.as_deref(), banner: None, facts, initial: true, buttons: false };
        self.hero(ui, hero);
    }

    fn top_songs(&mut self, ui: &mut Ui, songs: &[Track]) {
        let id = Id::unique("profile-all-songs");
        let all = ui.data(|d| d.get_temp::<bool>(id)).unwrap_or(false);
        let more = (songs.len() > SONGS).then_some(if all { "Show less" } else { "Show all" });
        if section_head(ui, "Top songs this month", more) {
            ui.data_mut(|d| d.insert_temp(id, !all));
        }
        let first = if all { songs.len() } else { SONGS };
        self.track_list(ui, "top", songs, ListOpts { album: true, art: true, first, ..Default::default() });
    }
}
