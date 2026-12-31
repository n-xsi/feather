//! The menus of songs, and the entries they share.

use crate::ui::{open::show_in_folder, prelude::*, rows::album_route, sidebar::LibKind, tracks::List};

impl App {
    /// What can be done with song `i` of a list.
    pub fn track_menu(&mut self, ui: &mut Ui, list: List, i: usize) {
        let t = &list.tracks[i];
        self.play_items(ui, list.key, list.tracks, i);
        // (Only songs on Spotify have an id; files can't be added to its playlists.)
        if !t.id.is_empty() {
            sub_menu(ui, ic::LIST, "Add to playlist", |ui| self.add_to_items(ui, t, list.editing));
        }
        if let Some(id) = list.editing {
            self.edit_items(ui, id, list.tracks, i);
        }
        self.go_items(ui, t);
        if let Some(file) = crate::local::path_of(&t.uri)
            && menu_pick(ui, ic::FOLDER, "Show in folder")
        {
            show_in_folder(&file);
        }
        if !t.id.is_empty() {
            let kind = if t.kind.is_empty() { "track" } else { &t.kind };
            self.copy_item(ui, &format!("{kind}/{}", t.id));
        }
        self.like_item(ui, t, list.key);
    }

    /// Play song `i` of a list, or put it in the queue.
    pub fn play_items(&mut self, ui: &mut Ui, key: &str, tracks: &[Track], i: usize) {
        if menu_pick(ui, ic::PLAY, "Play") {
            self.acts.push(Act::play(key, tracks, i));
        }
        if menu_pick(ui, ic::QUEUE, "Play next") {
            self.cmd(Cmd::PlayNext(tracks[i].clone()));
        }
        if menu_pick(ui, ic::ADD, "Add to queue") {
            self.cmd(Cmd::Enqueue(tracks[i].clone()));
        }
    }

    /// Go to a song's artist, or its album.
    pub fn go_items(&mut self, ui: &mut Ui, t: &Track) {
        if let Some(a) = t.artists.first().filter(|a| !a.id.is_empty())
            && menu_pick(ui, ic::PERSON, "Go to artist")
        {
            self.open(Route::Artist(a.id.clone()));
        }
        if let Some(album) = album_route(t)
            && menu_pick(ui, ic::ALBUM, "Go to album")
        {
            self.open(album);
        }
    }

    /// Add a song to Liked Songs, or remove it.
    pub fn like_item(&mut self, ui: &mut Ui, t: &Track, key: &str) {
        let Some(on) = self.liked(t, key) else { return };
        let (glyph, label) =
            if on { (ic::HEART_FILL, "Remove from Liked Songs") } else { (ic::HEART, "Add to Liked Songs") };
        if menu_pick(ui, glyph, label) {
            self.like(&t.id, !on);
        }
    }

    /// Copy the link of a page of Spotify's website ("album/ID").
    pub fn copy_item(&mut self, ui: &mut Ui, page: &str) {
        if menu_pick(ui, ic::COPY, "Copy link") {
            ui.ctx().copy_text(format!("https://open.spotify.com/{page}"));
            self.toast("Link copied");
        }
    }

    /// The playlists a song can be added to, in the sidebar's order. `open` is the playlist it's
    /// being added from, which is left out.
    fn add_to_items(&mut self, ui: &mut Ui, t: &Track, open: Option<&str>) {
        let lists: Vec<(String, String)> = self
            .sorted_items(Some(LibKind::Playlist), "", 64)
            .into_iter()
            .filter_map(|it| Some((it.key.strip_prefix("playlist:")?.to_owned(), it.title)))
            .filter(|(id, _)| Some(id.as_str()) != open && self.can_edit(id))
            .collect();
        if lists.is_empty() {
            small_label(ui, "No playlists to add to");
        }
        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            for (id, title) in lists {
                if menu_name(ui, &title).clicked() {
                    self.acts.push(Act::EditPlaylist(id, Edit::Add(t.clone())));
                    ui.close();
                }
            }
        });
    }

    /// Move or remove song `i` of a playlist the user can change.
    fn edit_items(&mut self, ui: &mut Ui, id: &str, tracks: &[Track], i: usize) {
        let t = &tracks[i];
        let last = tracks.len() - 1;
        if last > 0 {
            sub_menu(ui, ic::SORT, "Move", |ui| {
                let spots = [
                    (ic::UP, "To the top", i > 0, 0),
                    (ic::UP, "Up", i > 0, i.saturating_sub(1)),
                    (ic::DOWN, "Down", i < last, i + 1),
                    (ic::DOWN, "To the bottom", i < last, last),
                ];
                for (glyph, label, possible, to) in spots {
                    if possible && menu_item(ui, glyph, label).clicked() {
                        self.move_in_playlist(id, tracks, i, to);
                        ui.close();
                    }
                }
            });
        }
        // The Web API removes songs by URI, which doesn't work for local files.
        if !t.is_local {
            let copies = tracks.iter().filter(|x| x.uri == t.uri).count();
            let label = match copies {
                1 => "Remove from this playlist".to_owned(),
                n => format!("Remove all {n} copies from this playlist"),
            };
            if menu_pick(ui, ic::CLOSE, &label) {
                self.acts.push(Act::EditPlaylist(id.to_owned(), Edit::Remove(t.clone())));
            }
        }
    }
}
