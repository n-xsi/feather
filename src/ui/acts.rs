//! What a frame asks for. It's all done after drawing, so nothing changes under a page while it's
//! drawn.

use crate::{spotify::ANY_INDEX, ui::prelude::*};

pub enum Act {
    Stage(bool),
    /// Real full screen, always with the full-screen player
    Fullscreen(bool),
    Go(Route),
    Back,
    Forward,
    Play {
        key: String,
        tracks: Vec<Track>,
        index: usize,
    },
    /// Loads it first if needed
    PlayKey(String),
    EditPlaylist(String, Edit),
    Cmd(Cmd),
}

impl Act {
    /// And then what comes after it in the list
    pub fn play(key: &str, tracks: &[Track], index: usize) -> Self {
        Act::Play { key: key.to_owned(), tracks: tracks.to_vec(), index }
    }
}

impl App {
    pub fn cmd(&mut self, c: Cmd) {
        self.acts.push(Act::Cmd(c));
    }

    pub fn open(&mut self, r: Route) {
        self.acts.push(Act::Go(r));
    }

    /// For play buttons. If it's already playing (`here`), this pauses or resumes.
    pub fn play_or_pause(&mut self, here: bool, start: Act) {
        self.acts.push(if here { Act::Cmd(Cmd::TogglePause) } else { start });
    }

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

    /// Only asks once.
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

    pub fn play_key(&mut self, key: &str) {
        match self.tracks_for(key) {
            Some(tracks) if !tracks.is_empty() => {
                // the backend picks a random one with shuffle on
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

    /// Shown right away. The backend sends the real playlist once it's saved, or if that failed.
    fn edit_playlist(&mut self, id: String, edit: Edit) {
        if let Some(c) = self.colls.get_mut(&format!("playlist:{id}")) {
            edit.apply(c);
        }
        let title = self.playlist(&id).map(|p| p.name.clone()).unwrap_or_default();
        self.be.send(Cmd::EditPlaylist { id, title, edit });
    }
}
