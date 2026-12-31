//! Every song an artist is on.

use super::ArtistView;
use crate::{
    model::ArtistRef,
    ui::{filter::Filter, prelude::*},
};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SongSort {
    #[default]
    Newest,
    Oldest,
    Title,
}

impl SongSort {
    const ALL: [SongSort; 3] = [SongSort::Newest, SongSort::Oldest, SongSort::Title];

    fn label(self) -> &'static str {
        match self {
            SongSort::Newest => "Newest first",
            SongSort::Oldest => "Oldest first",
            SongSort::Title => "Title",
        }
    }
}

impl ArtistView {
    /// The songs the filter leaves, in the chosen order. (They come newest first.)
    fn choose(&self, songs: &[Track]) -> Vec<Track> {
        let filter = Filter::of(&self.filter);
        let mut list: Vec<Track> =
            songs.iter().filter(|t| filter.takes([t.name.as_str(), t.album_name()])).cloned().collect();
        match self.sort {
            SongSort::Newest => {}
            // Stable, so each release keeps its own track order.
            SongSort::Oldest => list.sort_by_cached_key(|t| t.album.as_ref().map(|a| a.release_date.clone())),
            SongSort::Title => list.sort_by_cached_key(|t| t.name.to_lowercase()),
        }
        list
    }
}

impl App {
    pub(super) fn artist_all_songs(&mut self, ui: &mut Ui, a: &ArtistPage) {
        let id = &a.artist.id;
        let Some(songs) = self.artists.songs.remove(id) else {
            if self.artists.songs_asked.insert(id.clone()) {
                self.be.send(Cmd::ArtistSongs(id.clone()));
            }
            quiet(ui, &format!("Gathering the songs of {}", plural(a.albums.len(), "release")));
            ui.add_space(12.0);
            return bone_rows(ui, 6);
        };
        let key = format!("artist-songs:{id}");
        let shown = self.artists.view.choose(&songs);
        self.artist_song_tools(ui, &key, &shown, songs.len());
        ui.add_space(14.0);
        if shown.is_empty() {
            empty(ui, "No songs match", "");
        } else {
            let by = [ArtistRef::from(&a.artist)];
            self.track_list(ui, &key, &shown, ListOpts { album: true, art: true, by: &by, ..Default::default() });
        }
        self.artists.songs.insert(id.clone(), songs);
    }

    /// Play what's shown, and choose what that is. `all` is how many songs there are in total.
    fn artist_song_tools(&mut self, ui: &mut Ui, key: &str, shown: &[Track], all: usize) {
        ui.horizontal(|ui| {
            ui.set_min_height(36.0);
            if btn(ui, "Play all", Look::Soft, !shown.is_empty()).clicked() {
                self.acts.push(Act::play(key, shown, 0));
            }
            ui.add_space(8.0);
            let view = &mut self.artists.view;
            if ui.available_width() > 460.0 {
                let mut count = plural(all, "song");
                if !Filter::of(&view.filter).is_empty() {
                    count = format!("{} of {count}", shown.len());
                }
                quiet(ui, &count);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                choice(ui, &mut view.sort, &SongSort::ALL.map(|s| (s, s.label())));
                let w = ui.available_width().min(240.0);
                search_field(ui, &mut view.filter, "artist-songs", "Filter songs or albums", w, 36.0, false);
            });
        });
    }
}
