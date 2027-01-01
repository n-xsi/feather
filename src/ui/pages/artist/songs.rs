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
    /// False if they were already there in the last pass.
    fn songs_opened(&mut self, ctx: &egui::Context) -> bool {
        let pass = ctx.cumulative_pass_nr();
        self.songs_drawn.replace(pass).is_none_or(|last| last + 1 < pass)
    }

    /// Filtered and sorted. `songs` is newest first.
    fn choose(&self, songs: &[Track]) -> Vec<Track> {
        let filter = Filter::of(&self.filter);
        let mut list: Vec<Track> =
            songs.iter().filter(|t| filter.takes([t.name.as_str(), t.album_name()])).cloned().collect();
        match self.sort {
            SongSort::Newest => {}
            // stable, so releases keep their track order
            SongSort::Oldest => list.sort_by_cached_key(|t| t.album.as_ref().map(|a| a.release_date.clone())),
            SongSort::Title => list.sort_by_cached_key(|t| t.name.to_lowercase()),
        }
        list
    }
}

impl App {
    pub(super) fn artist_all_songs(&mut self, ui: &mut Ui, a: &ArtistPage) {
        let id = &a.artist.id;
        // every time, in case it failed before
        if self.artists.view.songs_opened(ui.ctx()) {
            self.be.send(Cmd::ArtistSongs(id.clone()));
        }
        let Some(songs) = self.artists.songs.remove(id) else {
            quiet(ui, &format!("Loading songs from {}", plural(a.albums.len(), "release")));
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

    /// `all` is the number of songs without the filter.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_on_every_visit() {
        let (ctx, mut view) = (egui::Context::default(), ArtistView::default());
        // opened, still open, gone, back
        let asked = [true, true, false, true].map(|shown| {
            let mut asked = false;
            let drawn = ctx.run_ui(Default::default(), |ui| asked = shown && view.songs_opened(ui.ctx()));
            drawn.drop_without_applying_deltas();
            asked
        });
        assert_eq!(asked, [true, false, false, true]);
    }
}
