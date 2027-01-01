//! Everything an artist has released.

use crate::ui::prelude::*;

/// Release groups as Spotify names them, with their headings.
pub const GROUPS: [(&str, &str); 4] =
    [("album", "Albums"), ("single", "Singles and EPs"), ("compilation", "Compilations"), ("appears_on", "Appears on")];

impl App {
    pub(super) fn artist_discography(&mut self, ui: &mut Ui, a: &ArtistPage) {
        let any = |group: &str| a.albums.iter().any(|al| al.album_group == group);
        let mut kinds = vec![(None, "All")];
        kinds.extend(GROUPS.into_iter().filter(|(g, _)| any(g)).map(|(g, title)| (Some(g), title)));
        if kinds.len() > 2 {
            let group = &mut self.artists.view.group;
            if segments_fit(ui, &kinds) {
                segments(ui, group, &kinds, &a.artist.id);
            } else {
                // no room, but tabs can wrap
                let labels: Vec<&str> = kinds.iter().map(|(_, title)| *title).collect();
                let at = kinds.iter().position(|(g, _)| g == group).unwrap_or(0);
                if let Some(i) = tabs(ui, &labels, at, "artist-group") {
                    *group = kinds[i].0;
                }
            }
            ui.add_space(18.0);
        } else {
            ui.add_space(16.0);
        }
        let group = self.artists.view.group;
        let mut items: Vec<&Album> = a.albums.iter().filter(|al| group.is_none_or(|g| al.album_group == g)).collect();
        items.sort_by(|x, y| y.release_date.cmp(&x.release_date));
        if items.is_empty() {
            return empty(ui, "No releases found", "");
        }
        self.card_grid(ui, items.len(), |s, ui, rect, i| s.release_card(ui, rect, items[i]));
    }
}
