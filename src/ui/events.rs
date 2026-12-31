//! What the backend has to say, taken in at the start of each frame.

use crate::ui::{
    likes::Likes,
    onboarding::{Login, Setup},
    prelude::*,
    route::Nav,
};

impl App {
    pub fn take_events(&mut self) {
        // Previews show made-up data, which nothing may replace.
        let preview = config::is_preview();
        while let Ok(ev) = self.rx.try_recv() {
            if !preview {
                self.take_event(ev);
            }
        }
    }

    fn take_event(&mut self, ev: Ev) {
        match ev {
            // Signing in.
            Ev::NeedSetup => self.phase = Phase::Setup(Setup::default()),
            Ev::NeedLogin => {
                self.phase = Phase::Login(Login::default());
                self.reset_data();
            }
            Ev::LoggingIn(step) => {
                if !matches!(self.phase, Phase::Ready) {
                    self.phase = Phase::Login(Login { busy: true, step, ..Default::default() });
                }
            }
            Ev::LoginFailed(e) => self.phase = Phase::Login(Login { error: Some(e), ..Default::default() }),
            Ev::Ready(me) => {
                self.me = Some(me);
                self.phase = Phase::Ready;
                self.greet();
            }

            // Settings and the player.
            Ev::Settings(s) => {
                self.settings_page.client_id = s.client_id.clone();
                self.settings = s;
            }
            Ev::Engine(e) => {
                if e.state == EngineState::Ready && self.engine.state != EngineState::Ready {
                    self.settings_page.key.clear();
                }
                self.engine = e;
            }
            Ev::CacheInfo(sizes) => self.settings_page.cache_sizes = Some(sizes),
            Ev::Playback(p) => self.pb = p,

            // The library and Home.
            Ev::Library(playlists) => {
                self.library.playlists = playlists;
                self.library.loaded = true;
            }
            Ev::LibraryMore(more) => self.library.more = more,
            Ev::Local(songs) => self.set_local(songs),
            Ev::Home(h) => self.home = Some(h),
            Ev::Shelves(shelves) => self.shelves = shelves,
            Ev::Desktop(state) => self.on_desktop(state),
            Ev::Saved(id, on) => self.on_saved(id, on),
            Ev::AreSaved { at, songs } => {
                for (id, on) in songs {
                    self.likes.learn(id, on, at);
                }
            }

            // Pages.
            Ev::Collection(c) => {
                let (key, ready) = (c.key.clone(), !c.tracks.is_empty());
                self.colls.insert(key.clone(), c);
                if ready {
                    self.play_if_waiting(&key);
                }
            }
            Ev::CollectionMore { key, tracks, complete } => {
                if let Some(c) = self.colls.get_mut(&key) {
                    c.tracks.extend(tracks);
                    c.complete = complete;
                }
            }
            Ev::Artist(a) => {
                let key = format!("artist:{}", a.artist.id);
                self.artists.pages.insert(key.clone(), a);
                self.play_if_waiting(&key);
            }
            Ev::ArtistSongs(id, songs) => {
                self.artists.songs.insert(id, songs);
            }
            Ev::Search(r) => {
                if r.query == self.search.sent {
                    self.search.results = Some(r);
                }
            }
            Ev::History(plays) => self.history.plays = plays,
            Ev::Played(p) => {
                if self.history.asked {
                    self.history.plays.insert(0, p);
                }
            }
            Ev::Lyrics(l) => self.lyrics.take_in(l),
            Ev::Toast(text) => self.toast(text),
        }
    }

    /// The extra sign-in was added or removed.
    fn on_desktop(&mut self, state: DesktopState) {
        self.desktop = state;
        if state == DesktopState::On {
            // Ask again for pages that couldn't load, or had less to show, without it.
            self.requested.retain(|k| !k.starts_with("playlist:") && !k.starts_with("artist:"));
        } else {
            self.shelves.clear();
        }
    }

    /// A song was added to Liked Songs, or removed.
    fn on_saved(&mut self, id: String, on: bool) {
        self.likes.learn(id, on, Instant::now());
        self.colls.remove("liked");
        self.requested.remove("liked");
        if self.nav.route == Route::Liked {
            self.request(&Route::Liked);
        }
    }

    /// Play a list the user asked for before it was loaded.
    fn play_if_waiting(&mut self, key: &str) {
        if self.pending_play.as_deref() == Some(key) {
            self.pending_play = None;
            self.play_key(key);
        }
    }

    /// Forget what belongs to the account that was signed in.
    fn reset_data(&mut self) {
        self.me = None;
        self.library.playlists.clear();
        self.library.loaded = false;
        self.home = None;
        self.shelves.clear();
        self.colls.clear();
        self.artists.pages.clear();
        self.search.results = None;
        self.likes = Likes::default();
        self.requested.clear();
        self.nav = Nav::default();
    }
}
