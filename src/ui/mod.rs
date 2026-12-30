//! The interface: one `App` holding the UI state, drawn every frame. Each screen and
//! part of the window lives in its own module and adds its methods to `App`.

mod bidi;
mod column;
mod header;
mod keybinds;
mod lyrics;
mod now_playing;
mod onboarding;
mod pages;
mod player;
mod preview;
mod rows;
mod settings;
mod sidebar;
mod soft;
pub(crate) mod theme;
mod tint;
mod tracks;
mod updates;
mod widgets;

use column::{JUMP_H, text_pair};
use header::*;
use keybinds::{Action, Binding, Keybinds};
use now_playing::*;
use pages::*;
use player::*;
use rows::*;
use settings::*;
use sidebar::*;
use soft::*;
use theme::{ic, *};
use tint::Tint;
use tracks::*;
use widgets::*;

use crate::config::{self, REDIRECT_URI, Settings};
use crate::model::{self, Album, Artist, Me, Playlist, Track};
use crate::spotify::{
    ArtistPage, CacheSizes, Card, Cmd, Collection, DesktopState, Edit, EngineInfo, EngineState, Ev, Handle, Home, Kind,
    LibraryMore, Lyrics, Playback, Repeat, SearchResults, Shelf, Shortcut,
};
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontId, Frame, Galley, Id, Key, Margin, Painter, Pos2, Rect,
    Response, Sense, Stroke, Ui, Vec2, pos2, text::LayoutJob, vec2,
};
use std::{
    collections::HashMap,
    path::Path,
    sync::{Arc, mpsc::Receiver},
    time::{Duration, Instant},
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Route {
    Home,
    Search,
    Liked,
    Playlist(String),
    Album(String),
    Artist(String),
    Settings,
    Lyrics,
    /// Everything saved, or only one kind of it, as a grid.
    Library(Option<LibKind>),
    /// Music files on this PC.
    Local,
    /// Everything that plays next, to manage it.
    Queue,
    /// Songs played before.
    History,
}

impl Route {
    fn key(&self) -> Option<String> {
        match self {
            Route::Liked => Some("liked".into()),
            Route::Playlist(id) => Some(format!("playlist:{id}")),
            Route::Album(id) => Some(format!("album:{id}")),
            Route::Artist(id) => Some(format!("artist:{id}")),
            Route::Local => Some("local".into()),
            _ => None,
        }
    }
    fn from_key(key: &str) -> Option<Route> {
        let (k, id) = key.split_once(':').unwrap_or((key, ""));
        Some(match k {
            "liked" => Route::Liked,
            "local" => Route::Local,
            "history" => Route::History,
            "playlist" => Route::Playlist(id.into()),
            "album" => Route::Album(id.into()),
            "artist" => Route::Artist(id.into()),
            _ => return None,
        })
    }
}

enum Act {
    Immersive(bool),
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

/// How much of the layout fits the window's width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Fit {
    /// The sidebar, the page, and the column beside it.
    #[default]
    Full,
    /// The sidebar is folded to its rail, whatever the user chose.
    Rail,
    /// As `Rail`, and without the column.
    Slim,
}

impl Fit {
    fn of(width: f32) -> Self {
        // Without these the page would shrink to nothing.
        if width < 860.0 {
            Fit::Slim
        } else if width < 1120.0 {
            Fit::Rail
        } else {
            Fit::Full
        }
    }
}

/// Where the parts of the window lie: the page and the player bar are panels on the frame, the
/// sidebar and the column are on the frame itself.
struct Places {
    side: Rect,
    page: Rect,
    column: Option<Rect>,
    bar: Rect,
}

impl Places {
    fn of(full: Rect, folded: bool, column: bool) -> Self {
        // Very wide windows give the sides a little more.
        let wide = ((full.width() - 1440.0) / 700.0).clamp(0.0, 1.0);
        let side_w = if folded { SIDEBAR_RAIL } else { (SIDEBAR_W + 32.0 * wide).round() };
        let column_w = if column { (COLUMN_W + 48.0 * wide).round() } else { GAP };
        let bar =
            Rect::from_min_max(pos2(full.left() + GAP, full.bottom() - GAP - PLAYER_H), full.max - vec2(GAP, GAP));
        let bottom = bar.top() - GAP;
        let page =
            Rect::from_min_max(pos2(full.left() + side_w, full.top() + GAP), pos2(full.right() - column_w, bottom));
        Places {
            side: Rect::from_min_max(full.min, pos2(page.left(), bottom)),
            page,
            column: column.then(|| Rect::from_min_max(pos2(page.right(), full.top()), pos2(full.right(), bottom))),
            bar,
        }
    }
}

enum Phase {
    Starting,
    Setup { input: String, error: Option<String> },
    Login { busy: bool, error: Option<String>, step: String },
    Ready,
}

pub struct App {
    be: Handle,
    rx: Receiver<Ev>,
    phase: Phase,
    fit: Fit,
    me: Option<Me>,
    library: Vec<Playlist>,
    library_loaded: bool,
    /// Saved albums and followed artists.
    library_more: LibraryMore,
    lib_filter: String,
    /// The library filter box is open, and wants focus.
    lib_search: bool,
    lib_focus: bool,
    side: SidePrefs,
    /// The library page's filter.
    lib_page_q: String,
    /// Local music found on this PC, and the state of looking for it.
    local: Vec<Track>,
    local_loaded: bool,
    local_scanning: bool,
    local_requested: bool,
    local_q: String,
    /// Answer from the open "add folder" dialog.
    folder_pick: Option<Receiver<Option<std::path::PathBuf>>>,
    updater: crate::update::Updater,
    keybinds: Keybinds,
    /// The shortcut being recorded in Settings.
    recording: Option<Action>,
    settings_tab: SettingsTab,
    /// When to look for a new version next (unless updates are off).
    next_update_check: Instant,
    home: Option<Home>,
    /// Spotify's own home shelves, with the extra sign-in.
    shelves: Vec<Shelf>,
    desktop: DesktopState,
    /// Blurred copies of the last artists' pictures, by address.
    washes: Vec<(String, Wash)>,
    /// Heading of the shelf about to be drawn, if it scrolls (see `rail_head`).
    rail: Option<(Rect, Id)>,
    colls: HashMap<String, Collection>,
    artists: HashMap<String, ArtistPage>,
    artist_view: ArtistView,
    /// Every song per artist id, for the artist page's "All songs".
    artist_songs: HashMap<String, Vec<Track>>,
    artist_songs_requested: std::collections::HashSet<String>,
    /// Listening history, newest first, once asked for (see `page_history`).
    history: Vec<crate::history::Played>,
    history_asked: bool,
    history_filter: String,
    /// Last time unused cover art was freed.
    evicted_at: Instant,
    search_q: String,
    search_sent: String,
    search_edit: Option<Instant>,
    search: Option<SearchResults>,
    search_focus: bool,
    route: Route,
    back: Vec<Route>,
    fwd: Vec<Route>,
    requested: std::collections::HashSet<String>,
    pending_play: Option<String>,
    pb: Playback,
    saved: rows::Likes,
    /// Songs drawn this frame that aren't in `saved`, and when each was last asked about.
    unknown: Vec<String>,
    asked: HashMap<String, Instant>,
    toasts: Vec<(String, Instant)>,
    show_queue: bool,
    /// Lyrics of the current track, once looked up.
    lyrics: Option<Lyrics>,
    /// Track URI lyrics were last requested for.
    lyrics_req: String,
    /// Counts the lyrics received: a better set for the same song can follow the first.
    lyrics_serial: u64,
    sheet: Option<lyrics::Sheet>,
    /// Full-screen now-playing view.
    immersive: bool,
    /// Lyrics beside the cover in the full-screen view.
    immersive_lyrics: bool,
    /// The interface's colours, which follow the music.
    tint: Tint,
    /// How far this page scrolls before its top row needs a background. (Pages with a picture up
    /// there set it.)
    clear_top: f32,
    /// Where the part of this page ends that stands still at its left while the rest scrolls.
    still: f32,
    /// The column beside the page has room for "Jump back in".
    column_jumps: bool,
    /// Cover colours for the now-playing gradient: (art url, colours), plus the previous set and when it changed, for a crossfade.
    palette: Option<(String, Palette)>,
    palette_prev: Palette,
    palette_at: f64,
    /// What the full-screen controls are doing (see `Rest`).
    rest: Rest,
    /// Full-screen change to send to the window.
    fs_pending: Option<bool>,
    /// The window is in real full screen (only with the now-playing view).
    fullscreen: bool,
    seek_drag: Option<f32>,
    vol_before_mute: f32,
    last_scroll: f64,
    settings: Settings,
    client_id_input: String,
    engine: EngineInfo,
    key_input: String,
    cache_sizes: Option<CacheSizes>,
    acts: Vec<Act>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        theme::install_style(&cc.egui_ctx);
        egui_extras::install_image_loaders(&cc.egui_ctx);
        crate::art::ArtLoader::install(&cc.egui_ctx);
        #[cfg(windows)]
        crate::trim::watch(cc);
        // Previews never start the backend (it would take over the running player).
        let (be, rx) = if std::env::var("RESONA_PREVIEW").is_ok() {
            crate::spotify::dummy()
        } else {
            crate::spotify::start(cc.egui_ctx.clone())
        };
        let mut app = Self {
            be,
            rx,
            phase: Phase::Starting,
            fit: Fit::default(),
            me: None,
            library: Vec::new(),
            library_loaded: false,
            library_more: LibraryMore::default(),
            lib_filter: String::new(),
            lib_search: false,
            lib_focus: false,
            side: SidePrefs::load(),
            lib_page_q: String::new(),
            local: Vec::new(),
            local_loaded: false,
            local_scanning: false,
            local_requested: false,
            local_q: String::new(),
            folder_pick: None,
            updater: crate::update::Updater::new(cc.egui_ctx.clone()),
            keybinds: if std::env::var("RESONA_PREVIEW").is_ok() { Keybinds::default() } else { Keybinds::load() },
            recording: None,
            settings_tab: SettingsTab::default(),
            next_update_check: Instant::now() + Duration::from_secs(8),
            home: None,
            shelves: Vec::new(),
            desktop: DesktopState::Off,
            washes: Vec::new(),
            rail: None,
            colls: HashMap::new(),
            artists: HashMap::new(),
            artist_view: ArtistView::default(),
            artist_songs: HashMap::new(),
            artist_songs_requested: Default::default(),
            history: Vec::new(),
            history_asked: false,
            history_filter: String::new(),
            evicted_at: Instant::now(),
            search_q: String::new(),
            search_sent: String::new(),
            search_edit: None,
            search: None,
            search_focus: false,
            route: Route::Home,
            back: Vec::new(),
            fwd: Vec::new(),
            requested: Default::default(),
            pending_play: None,
            pb: Playback::default(),
            saved: Default::default(),
            unknown: Vec::new(),
            asked: HashMap::new(),
            toasts: Vec::new(),
            show_queue: true,
            lyrics: None,
            lyrics_req: String::new(),
            lyrics_serial: 0,
            sheet: None,
            immersive: false,
            immersive_lyrics: true,
            tint: Tint::default(),
            clear_top: 0.0,
            still: 0.0,
            column_jumps: false,
            palette: None,
            palette_prev: DEFAULT_PALETTE,
            palette_at: -10.0,
            rest: Rest::default(),
            fs_pending: None,
            fullscreen: false,
            seek_drag: None,
            vol_before_mute: 0.6,
            last_scroll: -1.0,
            settings: Settings::default(),
            client_id_input: String::new(),
            engine: EngineInfo::default(),
            key_input: String::new(),
            cache_sizes: None,
            acts: Vec::new(),
        };
        if std::env::var("RESONA_PREVIEW").is_ok() {
            app.preview();
        }
        app
    }

    fn drain(&mut self) {
        if std::env::var("RESONA_PREVIEW").is_ok() {
            while self.rx.try_recv().is_ok() {}
            return;
        }
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                Ev::NeedSetup => {
                    self.phase = Phase::Setup { input: String::new(), error: None };
                }
                Ev::NeedLogin => {
                    self.phase = Phase::Login { busy: false, error: None, step: String::new() };
                    self.reset_data();
                }
                Ev::LoggingIn(step) => {
                    if !matches!(self.phase, Phase::Ready) {
                        self.phase = Phase::Login { busy: true, error: None, step };
                    }
                }
                Ev::LoginFailed(e) => {
                    self.phase = Phase::Login { busy: false, error: Some(e), step: String::new() };
                }
                Ev::Settings(st) => {
                    self.client_id_input = st.client_id.clone();
                    self.settings = st;
                }
                Ev::Engine(e) => {
                    if e.state == EngineState::Ready && self.engine.state != EngineState::Ready {
                        self.key_input.clear();
                    }
                    self.engine = e;
                }
                Ev::CacheInfo(c) => self.cache_sizes = Some(c),
                Ev::Ready(me) => {
                    self.me = Some(me);
                    self.phase = Phase::Ready;
                }
                Ev::Library(l) => {
                    self.library = l;
                    self.library_loaded = true;
                }
                Ev::Home(h) => self.home = Some(h),
                Ev::Shelves(s) => self.shelves = s,
                Ev::Desktop(d) => {
                    self.desktop = d;
                    if d != DesktopState::On {
                        self.shelves.clear();
                    } else {
                        // Ask again for pages that couldn't load, or had less to show, without it.
                        self.requested.retain(|k| !k.starts_with("playlist:") && !k.starts_with("artist:"));
                    }
                }
                Ev::LibraryMore(m) => self.library_more = m,
                Ev::Local(t) => self.set_local(t),
                Ev::Collection(c) => {
                    let key = c.key.clone();
                    let ready = !c.tracks.is_empty();
                    self.colls.insert(key.clone(), c);
                    if ready && self.pending_play.as_deref() == Some(key.as_str()) {
                        self.pending_play = None;
                        self.play_key(&key);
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
                    self.artists.insert(key.clone(), a);
                    if self.pending_play.as_deref() == Some(key.as_str()) {
                        self.pending_play = None;
                        self.play_key(&key);
                    }
                }
                Ev::ArtistSongs(id, songs) => {
                    self.artist_songs.insert(id, songs);
                }
                Ev::History(list) => self.history = list,
                Ev::Played(p) => {
                    if self.history_asked {
                        self.history.insert(0, p);
                    }
                }
                Ev::Search(r) => {
                    if r.query == self.search_sent {
                        self.search = Some(r);
                    }
                }
                Ev::Playback(p) => self.pb = p,
                Ev::Saved(id, s) => {
                    self.saved.learn(id, s, Instant::now());
                    self.colls.remove("liked");
                    self.requested.remove("liked");
                    if self.route == Route::Liked {
                        self.request(&Route::Liked);
                    }
                }
                Ev::AreSaved { at, songs } => {
                    for (id, on) in songs {
                        self.saved.learn(id, on, at);
                    }
                }
                Ev::Toast(t) => self.toasts.push((t, Instant::now())),
                Ev::Lyrics(l) => {
                    if l.uri == self.lyrics_req {
                        self.lyrics = Some(l);
                        self.lyrics_serial += 1;
                    }
                }
            }
        }
    }

    fn reset_data(&mut self) {
        self.me = None;
        self.library.clear();
        self.library_loaded = false;
        self.home = None;
        self.shelves.clear();
        self.colls.clear();
        self.artists.clear();
        self.search = None;
        self.saved.clear();
        self.asked.clear();
        self.requested.clear();
        self.route = Route::Home;
        self.back.clear();
        self.fwd.clear();
    }

    fn request(&mut self, r: &Route) {
        let Some(key) = r.key() else { return };
        if !self.requested.insert(key) {
            return;
        }
        self.be.send(match r.clone() {
            Route::Liked => Cmd::Liked,
            Route::Playlist(id) => {
                let snap = self.library.iter().find(|p| p.id == id).map(|p| p.snapshot_id.clone());
                Cmd::Playlist(id, snap)
            }
            Route::Album(id) => Cmd::Album(id),
            Route::Artist(id) => Cmd::Artist(id),
            _ => return,
        });
    }

    fn go(&mut self, r: Route) {
        if r == self.route {
            return;
        }
        self.request(&r);
        if r == Route::Search {
            self.search_focus = true;
        }
        if r == Route::Settings {
            self.be.send(Cmd::CacheInfo);
        }
        let old = std::mem::replace(&mut self.route, r);
        self.back.push(old);
        self.fwd.clear();
    }

    fn tracks_for(&self, key: &str) -> Option<Vec<Track>> {
        if key.starts_with("artist:") {
            return self.artists.get(key).map(|a| a.top.clone());
        }
        self.colls.get(key).map(|c| c.tracks.clone())
    }

    fn play_key(&mut self, key: &str) {
        match self.tracks_for(key) {
            Some(t) if !t.is_empty() => {
                // The backend picks a random start when shuffle is on.
                self.be.send(Cmd::Play { key: key.to_owned(), tracks: t, index: crate::spotify::ANY_INDEX });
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

    fn apply(&mut self) {
        for a in std::mem::take(&mut self.acts) {
            match a {
                // The now-playing view; leaving it also leaves full screen.
                Act::Immersive(on) => {
                    self.immersive = on;
                    if !on && self.fullscreen {
                        self.fullscreen = false;
                        self.fs_pending = Some(false);
                    }
                }
                // Real full screen, always with the now-playing view.
                Act::Fullscreen(on) => {
                    if on != self.fullscreen {
                        self.fullscreen = on;
                        self.fs_pending = Some(on);
                    }
                    if on {
                        self.immersive = true;
                    }
                }
                Act::Go(r) => {
                    self.immersive = false;
                    if self.fullscreen {
                        self.fullscreen = false;
                        self.fs_pending = Some(false);
                    }
                    self.go(r)
                }
                Act::Back => {
                    if let Some(r) = self.back.pop() {
                        let old = std::mem::replace(&mut self.route, r);
                        self.fwd.push(old);
                    }
                }
                Act::Forward => {
                    if let Some(r) = self.fwd.pop() {
                        let old = std::mem::replace(&mut self.route, r);
                        self.back.push(old);
                    }
                }
                Act::Play { key, tracks, index } => self.be.send(Cmd::Play { key, tracks, index }),
                Act::PlayKey(k) => self.play_key(&k),
                Act::EditPlaylist(id, edit) => {
                    // Shown right away; the backend sends the playlist again once it's saved, or
                    // if it couldn't be.
                    if let Some(c) = self.colls.get_mut(&format!("playlist:{id}")) {
                        edit.apply(c);
                    }
                    let title = self.library.iter().find(|p| p.id == id).map(|p| p.name.clone()).unwrap_or_default();
                    self.be.send(Cmd::EditPlaylist { id, title, edit });
                }
                Act::Cmd(c) => self.be.send(c),
            }
        }
    }

    fn is_ctx(&self, key: &str) -> bool {
        self.pb.context.as_deref() == Some(key)
    }

    /// Whether the signed-in user may change this playlist's songs.
    fn can_edit(&self, id: &str) -> bool {
        let me = self.me.as_ref().map(|m| m.id.as_str()).unwrap_or("");
        self.library.iter().any(|p| p.id == id && p.editable_by(me))
    }

    fn cur_uri(&self) -> Option<String> {
        self.pb.track.as_ref().map(|t| t.uri.clone())
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        // While a shortcut is being recorded in Settings, keys go there instead.
        if self.recording.is_some() {
            if self.route != Route::Settings {
                self.recording = None;
            }
            return;
        }
        let typing = ctx.memory(|m| m.focused().is_some());
        let (actions, mouse_back, mouse_fwd, esc) = ctx.input(|i| {
            (
                self.keybinds.pressed(i, typing),
                i.pointer.button_pressed(egui::PointerButton::Extra1),
                i.pointer.button_pressed(egui::PointerButton::Extra2),
                i.key_pressed(Key::Escape),
            )
        });
        if mouse_back {
            self.acts.push(Act::Back);
        }
        if mouse_fwd {
            self.acts.push(Act::Forward);
        }
        if self.immersive && esc {
            self.acts.push(Act::Immersive(false));
        }
        for a in actions {
            self.run_action(a);
        }
    }

    fn run_action(&mut self, a: Action) {
        let cmd = |s: &mut Self, c: Cmd| s.acts.push(Act::Cmd(c));
        match a {
            Action::PlayPause => cmd(self, Cmd::TogglePause),
            Action::Next => cmd(self, Cmd::Next),
            Action::Previous => cmd(self, Cmd::Prev),
            Action::SeekForward | Action::SeekBack => {
                let Some(dur) = self.pb.track.as_ref().map(|t| t.duration_ms) else { return };
                let now = self.pb.position_now();
                let to = if a == Action::SeekForward {
                    (now + 10_000).min(dur.saturating_sub(500))
                } else {
                    now.saturating_sub(10_000)
                };
                cmd(self, Cmd::Seek(to));
            }
            Action::VolumeUp => cmd(self, Cmd::Volume((self.pb.volume + 0.05).min(1.0))),
            Action::VolumeDown => cmd(self, Cmd::Volume((self.pb.volume - 0.05).max(0.0))),
            Action::Mute => {
                if self.pb.volume > 0.001 {
                    self.vol_before_mute = self.pb.volume;
                    cmd(self, Cmd::Volume(0.0));
                } else {
                    cmd(self, Cmd::Volume(self.vol_before_mute.max(0.05)));
                }
            }
            Action::Shuffle => cmd(self, Cmd::Shuffle(!self.pb.shuffle)),
            Action::Repeat => {
                let next = match self.pb.repeat {
                    Repeat::Off => Repeat::All,
                    Repeat::All => Repeat::One,
                    Repeat::One => Repeat::Off,
                };
                cmd(self, Cmd::Repeat(next));
            }
            Action::Like => {
                let Some(t) = self.pb.track.clone() else { return };
                if let Some(on) = self.liked(&t, "") {
                    self.like(&t.id, !on);
                }
            }
            Action::Search => {
                self.search_focus = true;
                self.acts.push(Act::Go(Route::Search));
            }
            Action::Back => self.acts.push(Act::Back),
            Action::Forward => self.acts.push(Act::Forward),
            Action::ToggleSidebar => {
                let on = !self.side.collapsed;
                self.set_collapsed(on);
            }
            Action::ToggleQueue => self.toggle_next(),
            Action::Lyrics => {
                self.acts.push(if self.route == Route::Lyrics { Act::Back } else { Act::Go(Route::Lyrics) })
            }
            Action::NowPlaying => self.acts.push(Act::Immersive(!self.immersive)),
            Action::Fullscreen => self.acts.push(Act::Fullscreen(!self.fullscreen)),
            Action::Settings => self.acts.push(Act::Go(Route::Settings)),
            Action::Queue => self.acts.push(Act::Go(Route::Queue)),
            Action::History => self.acts.push(Act::Go(Route::History)),
        }
    }

    /// Everything but the full-screen player and signing in.
    fn shell(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let at = Places::of(full, self.folded(), self.has_column());
        paint_frame(ui.painter(), full);
        drag_zone(ui, Rect::from_min_size(full.min, vec2(full.width(), GAP + TOP_H)), "drag-frame");

        // Hover effects pause while the wheel moves content, and under the page's top row (see
        // `hover_ok`).
        let now = ctx.input(|i| i.time);
        // Touchpads can send a trickle of tiny scroll events while fingers rest on them, so only
        // real movement counts, and moving the pointer brings hover back at once.
        let (scrolled, moved, pointer) = ctx
            .input(|i| (i.smooth_scroll_delta.length() > 1.0, i.pointer.delta() != Vec2::ZERO, i.pointer.hover_pos()));
        if scrolled {
            self.last_scroll = now;
        } else if moved {
            self.last_scroll = f64::NEG_INFINITY;
        }
        let scrolling = now - self.last_scroll < 0.15;
        let top = Rect::from_min_size(at.page.min, vec2(at.page.width(), TOP_H));
        let covered = pointer.is_some_and(|p| top.contains(p));
        let dragging = ctx.dragged_id().is_some();
        ctx.data_mut(|d| d.insert_temp(Id::unique("resona-no-hover"), scrolling || covered || dragging));
        if scrolling {
            ctx.request_repaint_after(Duration::from_millis(160));
        }

        self.sidebar(ui, at.side);
        self.column_jumps = false;
        if let Some(r) = at.column {
            self.column(ui, r);
        }
        let over = self.page(ui, at.page, full);
        self.player_bar(ui, at.bar);
        // At the end of the column's heading, or of the page's top row if there's no column.
        let right = if at.column.is_some() { full.right() - 12.0 } else { at.page.right() - 12.0 };
        let rest = if over && at.column.is_none() { TEXT } else { tone().dim };
        window_buttons(ui, right, at.page.top() + TOP_H / 2.0, rest, tone().raised);
        self.ask_liked(scrolling);
        self.toasts(&ctx, at.page);
    }

    /// The page: a panel whose content scrolls under its top row. Returns whether that row is over
    /// a picture.
    fn page(&mut self, ui: &mut Ui, page: Rect, full: Rect) -> bool {
        ui.painter().rect_filled(page, R_PAGE, tone().page);
        // Very wide pages keep their content together in the middle.
        let side = if page.width() < 640.0 { 20.0 } else { 30.0 };
        let w = (page.width() - 2.0 * side).min(PAGE_MAX).floor();
        let left = (page.center().x - w / 2.0).round();
        (self.clear_top, self.still) = (0.0, 0.0);

        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(page).id_salt("page"));
        inner.set_clip_rect(page);
        let mut area = egui::ScrollArea::vertical()
            .id_salt(format!("{:?}", self.route))
            .auto_shrink([false, false])
            .scroll_bar_rect(Rect::from_min_max(page.min + vec2(0.0, TOP_H), page.max - vec2(5.0, 14.0)));
        // Preview only: start scrolled down, to check the lower part of a page.
        if let Some(y) = std::env::var("RESONA_PREVIEW_SCROLL").ok().and_then(|v| v.parse::<f32>().ok()) {
            area = area.vertical_scroll_offset(y);
        }
        let out = area.show(&mut inner, |ui| {
            let r = Rect::from_min_size(pos2(left, ui.cursor().top() + TOP_H + 6.0), vec2(w, f32::INFINITY));
            ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| {
                ui.set_width(w);
                match self.route.clone() {
                    Route::Home => self.page_home(ui),
                    Route::Settings => self.page_settings(ui),
                    Route::Lyrics => self.page_lyrics(ui),
                    Route::Library(kind) => self.page_library(ui, kind),
                    Route::Local => self.page_local(ui),
                    Route::Queue => self.page_queue(ui),
                    Route::History => self.page_history(ui),
                    Route::Search => self.page_search(ui),
                    Route::Artist(id) => self.page_artist(ui, &id),
                    r => {
                        let key = r.key().unwrap_or_default();
                        self.page_collection(ui, &key)
                    }
                }
            });
            if self.route != Route::Lyrics {
                ui.add_space(32.0);
            }
        });
        let scrolled = out.state.clamped_offset().y;
        if self.clear_top > 0.0 {
            // A picture reaches the page's corners.
            round_corners(ui.painter(), page, R_PAGE as f32, |p| frame_at(full, p));
        }
        let solid = smooth((scrolled - self.clear_top) / 20.0);
        self.top_row(ui, page, left..=left + w, solid);
        self.over_picture(solid)
    }

    /// Ask which of the songs just drawn are liked, once the page stands still.
    fn ask_liked(&mut self, scrolling: bool) {
        let mut ids = std::mem::take(&mut self.unknown);
        if scrolling || ids.is_empty() {
            return;
        }
        ids.retain(|id| {
            // Asked again after a while, in case the answer never came.
            let due = self.asked.get(id).is_none_or(|t| t.elapsed() > Duration::from_secs(60));
            if due {
                self.asked.insert(id.clone(), Instant::now());
            }
            due
        });
        for ids in ids.chunks(crate::spotify::CHECK_MAX) {
            self.be.send(Cmd::CheckSaved(ids.to_vec()));
        }
    }

    /// Show or hide what plays next: a column of its own, or without room for that, the queue page.
    fn toggle_next(&mut self) {
        if self.route == Route::Queue {
            self.acts.push(Act::Back);
        } else if self.fit == Fit::Slim {
            self.acts.push(Act::Go(Route::Queue));
        } else {
            self.show_queue = !self.show_queue;
        }
    }

    fn toasts(&mut self, ctx: &egui::Context, page: Rect) {
        const SHOWN: f32 = 3.5;
        self.toasts.retain(|(_, t)| t.elapsed().as_secs_f32() < SHOWN);
        let Some((msg, at)) = self.toasts.last() else { return };
        let screen = ctx.content_rect();
        let stage = tone().stage;
        // Over the lower part of the page, or low in the full-screen player.
        let offset = if stage {
            vec2(-60.0, -28.0)
        } else {
            vec2(page.center().x - screen.center().x, page.bottom() - 20.0 - screen.bottom())
        };
        let (fill, ink) = if stage { (stage::ACCENT, Color32::WHITE) } else { (TEXT, INK) };
        let age = at.elapsed().as_secs_f32();
        let shown = if stage { 1.0 } else { (age / 0.15).min((SHOWN - age) / 0.25).clamp(0.0, 1.0) };
        egui::Area::new(Id::unique("toast"))
            .order(egui::Order::Tooltip)
            .anchor(Align2::CENTER_BOTTOM, offset)
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_opacity(shown);
                let round = if stage { 8 } else { R_CARD };
                Frame::new().fill(fill).corner_radius(round).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
                    ui.set_max_width(screen.width() * 0.5);
                    ui.label(wrap_galley(ui, msg, semi(14.0), ink, screen.width() * 0.5, 3));
                });
            });
        ctx.request_repaint_after(Duration::from_millis(if shown < 1.0 { 16 } else { 250 }));
    }

    /// Colours for this frame: the full-screen player has its own, the rest follows the music.
    fn colour(&mut self, ctx: &egui::Context, stage: bool) {
        let t = if stage {
            stage::TONES
        } else {
            let last = || self.home.as_ref().and_then(|h| h.recent.first());
            let cover = self.pb.track.as_ref().or_else(last).and_then(|t| t.image(64));
            self.tint.follow(ctx, cover.as_deref())
        };
        if t != tone() {
            set_tone(t);
            color_style(ctx);
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.drain();
        let ctx = ui.ctx().clone();
        // Let go of cover art that hasn't been on screen for two minutes.
        if self.evicted_at.elapsed() > Duration::from_secs(10) {
            self.evicted_at = Instant::now();
            crate::art::evict_unused(&ctx, Duration::from_secs(120));
        }
        self.auto_update(&ctx);
        self.fit = Fit::of(ctx.content_rect().width());
        let ready = matches!(self.phase, Phase::Ready);
        self.colour(&ctx, ready && self.immersive);
        if ready && self.immersive {
            self.shortcuts(&ctx);
            self.want_lyrics();
            egui::CentralPanel::no_frame().show(ui, |ui| self.immersive_view(ui));
            if !self.fullscreen {
                resize_edges(&ctx);
            }
            self.toasts(&ctx, ctx.content_rect());
            self.apply();
            self.send_fullscreen(&ctx);
            return;
        }
        resize_edges(&ctx);
        if ready {
            self.shortcuts(&ctx);
            self.want_lyrics();
            egui::CentralPanel::no_frame().show(ui, |ui| self.shell(ui));
        } else {
            egui::CentralPanel::no_frame().show(ui, |ui| self.sign_in(ui));
        }
        focus_ring(&ctx);

        // Preview only: an open context menu, to check its size.
        if std::env::var("RESONA_PREVIEW_MENU").is_ok() {
            egui::Popup::new(
                Id::unique("preview-menu"),
                ctx.clone(),
                pos2(160.0, 430.0),
                egui::LayerId::new(egui::Order::Foreground, Id::unique("preview-menu-layer")),
            )
            .open(true)
            .kind(egui::PopupKind::Menu)
            .show(|ui| {
                menu_item(ui, ic::PLAY, "Play");
                menu_item(ui, ic::SHUFFLE, "Shuffle play");
                menu_item(ui, ic::PIN, "Pin to top");
                menu_item(ui, ic::COPY, "Copy link");
            });
        }
        self.apply();
        self.send_fullscreen(&ctx);
    }

    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] {
        tone().frame[0].to_normalized_gamma_f32()
    }

    fn on_exit(&mut self) {
        self.be.send(Cmd::Quit);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whatever the width, the page keeps enough room to be used.
    #[test]
    fn the_page_always_has_room() {
        for w in (480..2600).step_by(10) {
            let w = w as f32;
            let fit = Fit::of(w);
            let full = Rect::from_min_size(Pos2::ZERO, vec2(w, 720.0));
            let page = Places::of(full, fit != Fit::Full, fit != Fit::Slim).page.width();
            assert!(page >= 400.0, "{page} left at {w}");
        }
    }
}
