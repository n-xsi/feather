//! What a frame asks for. Pages are taken apart while they're drawn, so nothing changes under them:
//! it's all done together once the frame is finished.

use crate::{spotify::ANY_INDEX, ui::prelude::*};

pub enum Act {
    /// Open the full-screen player, or leave it.
    Stage(bool),
    /// Real full screen, which always has the full-screen player.
    Fullscreen(bool),
    Go(Route),
    Back,
    Forward,
    Play {
        key: String,
        tracks: Vec<Track>,
        index: usize,
    },
    /// Play a collection by key, loading it first if needed.
    PlayKey(String),
    /// Change the songs of a playlist (by id).
    EditPlaylist(String, Edit),
    Cmd(Cmd),
}

impl Act {
    /// Play a song of a list, and then what follows it there.
    pub fn play(key: &str, tracks: &[Track], index: usize) -> Self {
        Act::Play { key: key.to_owned(), tracks: tracks.to_vec(), index }
    }
}

impl App {
    /// Tell the backend something, once this frame is drawn.
    pub fn cmd(&mut self, c: Cmd) {
        self.acts.push(Act::Cmd(c));
    }

    /// Open a page, once this frame is drawn.
    pub fn open(&mut self, r: Route) {
        self.acts.push(Act::Go(r));
    }

    /// What a play button does: start something, or if it's `here`, on now, pause or go on.
    pub fn play_or_pause(&mut self, here: bool, start: Act) {
        self.acts.push(if here { Act::Cmd(Cmd::TogglePause) } else { start });
    }

    /// Do what this frame asked for.
    pub fn apply(&mut self) {
        for act in std::mem::take(&mut self.acts) {
            match act {
                Act::Stage(on) => self.stage.show(on),
                Act::Fullscreen(on) => self.stage.set_fullscreen(on),
                Act::Go(r) => {
                    self.stage.show(false);
                    self.go(r);
                }
                Act::Back => self.nav.go_back(),
                Act::Forward => self.nav.go_forward(),
                Act::Play { key, tracks, index } => self.be.send(Cmd::Play { key, tracks, index }),
                Act::PlayKey(key) => self.play_key(&key),
                Act::EditPlaylist(id, edit) => self.edit_playlist(id, edit),
                Act::Cmd(c) => self.be.send(c),
            }
        }
    }

    fn go(&mut self, r: Route) {
        if r == self.nav.route {
            return;
        }
        self.request(&r);
        if r == Route::Search {
            self.search.focus = true;
        }
        if r == Route::Settings {
            self.be.send(Cmd::CacheInfo);
        }
        self.nav.open(r);
    }

    /// Load what a page shows, unless that was asked for before.
    pub fn request(&mut self, r: &Route) {
        let Some(key) = r.key() else { return };
        if !self.requested.insert(key) {
            return;
        }
        self.be.send(match r.clone() {
            Route::Liked => Cmd::Liked,
            Route::Playlist(id) => {
                let snapshot = self.playlist(&id).map(|p| p.snapshot_id.clone());
                Cmd::Playlist(id, snapshot)
            }
            Route::Album(id) => Cmd::Album(id),
            Route::Artist(id) => Cmd::Artist(id),
            _ => return,
        });
    }

    /// Play a list, now or as soon as it's loaded.
    pub fn play_key(&mut self, key: &str) {
        match self.tracks_for(key) {
            Some(tracks) if !tracks.is_empty() => {
                // The backend picks a random start when shuffle is on.
                self.be.send(Cmd::Play { key: key.to_owned(), tracks, index: ANY_INDEX });
            }
            _ => {
                self.pending_play = Some(key.to_owned());
                if let Some(r) = Route::from_key(key) {
                    self.requested.remove(key);
                    self.request(&r);
                }
            }
        }
    }

    /// Changes to a playlist are shown right away; the backend sends it again once they're saved,
    /// or if they couldn't be.
    fn edit_playlist(&mut self, id: String, edit: Edit) {
        if let Some(c) = self.colls.get_mut(&format!("playlist:{id}")) {
            edit.apply(c);
        }
        let title = self.playlist(&id).map(|p| p.name.clone()).unwrap_or_default();
        self.be.send(Cmd::EditPlaylist { id, title, edit });
    }
}
