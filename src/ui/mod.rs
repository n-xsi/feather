//! The interface: one `App` that holds its state, drawn anew every frame. Each page and part of the
//! window has a module of its own, which adds methods to `App` and keeps what it needs between
//! frames in a struct.

mod acts;
mod appearance;
mod bidi;
mod blur;
mod cards;
mod column;
mod device;
mod events;
mod filter;
mod glass;
mod header;
mod jump;
mod keybinds;
mod layout;
mod likes;
mod links;
mod lookup;
mod lyrics;
mod motion;
mod oklab;
mod onboarding;
mod open;
mod pages;
mod palette;
mod place_menu;
mod player;
mod prelude;
mod preview;
mod queue;
mod reorder;
mod route;
mod rows;
mod settings;
mod shell;
mod shortcuts;
mod sidebar;
mod soft_text;
mod stage;
mod surface;
mod theme;
mod tint;
mod toasts;
mod track_menu;
mod tracks;
mod up_next;
mod updates;
mod widgets;
mod window;

use crate::{
    art::{self, ArtLoader},
    spotify::{self, Handle},
};
use appearance::Appearance;
use glass::Glass;
use keybinds::Keybinds;
use likes::Likes;
use lyrics::LyricsView;
use onboarding::Welcome;
use pages::{Artists, History, LocalFiles, Search};
use player::SongClock;
use prelude::*;
use route::Nav;
use settings::SettingsPage;
use shell::PageState;
use sidebar::{Library, SidePrefs};
use stage::Stage;
use std::collections::HashSet;
use tint::Tint;
use updates::Updates;
use window::resize_edges;

pub struct App {
    // The backend, and what this frame wants from it and from the interface itself.
    be: Handle,
    rx: Receiver<Ev>,
    acts: Vec<Act>,

    // The window.
    phase: Phase,
    welcome: Welcome,
    fit: Fit,
    nav: Nav,
    page: PageState,
    /// How it looks: the user's choices, and the colours of the moment.
    look: Appearance,
    tint: Tint,
    glass: Glass,
    toasts: Vec<(String, Instant)>,
    keybinds: Keybinds,
    updates: Updates,
    /// What plays next is shown in a column of its own.
    show_queue: bool,
    /// When the wheel last moved something.
    last_scroll: f64,
    /// When unused cover art was last freed.
    evicted_at: Instant,

    // The account and the player.
    settings: Settings,
    me: Option<Me>,
    desktop: DesktopState,
    engine: EngineInfo,
    pb: Playback,
    clock: SongClock,
    /// Where in the song the pointer has dragged its progress to, 0..1.
    seek_drag: Option<f32>,
    vol_before_mute: f32,
    /// A list to play once it's loaded.
    pending_play: Option<String>,

    // What the pages show.
    library: Library,
    side: SidePrefs,
    local: LocalFiles,
    likes: Likes,
    /// Playlists, albums and other lists of songs that were opened, by key.
    colls: HashMap<String, Collection>,
    artists: Artists,
    /// Keys of what has been asked for.
    requested: HashSet<String>,
    home: Option<Home>,
    /// Spotify's own shelves for Home, with the extra sign-in.
    shelves: Vec<Shelf>,
    history: History,
    search: Search,
    lyrics: LyricsView,
    stage: Stage,
    settings_page: SettingsPage,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let ctx = &cc.egui_ctx;
        install_fonts(ctx);
        install_style(ctx);
        egui_extras::install_image_loaders(ctx);
        ArtLoader::install(ctx);
        let preview = config::is_preview();
        #[cfg(windows)]
        {
            crate::trim::watch(cc);
            if !preview {
                crate::instance::mark(cc);
            }
        }
        // Previews never start the backend: it would take over the player that's running.
        let (be, rx) = if preview { spotify::dummy() } else { spotify::start(ctx.clone()) };
        let mut app = App {
            be,
            rx,
            acts: Vec::new(),
            phase: Phase::Starting,
            welcome: Welcome { open: false, back: config::had_old_name() },
            fit: Fit::default(),
            nav: Nav::default(),
            page: PageState::default(),
            look: if preview { Appearance::default() } else { Appearance::load() },
            tint: Tint::default(),
            glass: Glass::default(),
            toasts: Vec::new(),
            keybinds: if preview { Keybinds::default() } else { Keybinds::load() },
            updates: Updates::new(ctx.clone()),
            show_queue: true,
            last_scroll: -1.0,
            evicted_at: Instant::now(),
            settings: Settings::default(),
            me: None,
            desktop: DesktopState::Off,
            engine: EngineInfo::default(),
            pb: Playback::default(),
            clock: SongClock::default(),
            seek_drag: None,
            vol_before_mute: 0.6,
            pending_play: None,
            library: Library::default(),
            side: SidePrefs::load(),
            local: LocalFiles::default(),
            likes: Likes::default(),
            colls: HashMap::new(),
            artists: Artists::default(),
            requested: HashSet::new(),
            home: None,
            shelves: Vec::new(),
            history: History::default(),
            search: Search::default(),
            lyrics: LyricsView::default(),
            stage: Stage::default(),
            settings_page: SettingsPage::default(),
        };
        if preview {
            app.preview();
        }
        app
    }

    /// Let go of cover art that hasn't been on screen for two minutes.
    fn free_art(&mut self, ctx: &egui::Context) {
        if self.evicted_at.elapsed() > Duration::from_secs(10) {
            self.evicted_at = Instant::now();
            art::evict_unused(ctx, Duration::from_secs(120));
        }
    }

    /// Colours for this frame. In the full-screen player (`stage`), they come with its typefaces.
    fn colour(&mut self, ctx: &egui::Context, stage: bool) {
        glass::pause();
        let last = || self.home.as_ref().and_then(|h| h.recent.first());
        let cover = self.pb.track.as_ref().or_else(last).and_then(|t| t.image(64));
        if self.look.changing {
            self.tint.follow(ctx, cover.as_deref());
        } else {
            self.tint.stay(ctx, &self.look);
        }
        let t = if !stage {
            self.surfaces(ctx, cover.as_deref())
        } else if self.look.changing || !self.look.stage_follows {
            self.tint.now(ctx).tones().on_stage()
        } else {
            self.stage.tint.follow(ctx, cover.as_deref());
            self.stage.tint.now(ctx).tones().on_stage()
        };
        if t != tone() {
            set_tone(t);
            color_style(ctx);
        }
    }

    /// Colours for everything but the full-screen player, on solid surfaces or on glass.
    fn surfaces(&mut self, ctx: &egui::Context, cover: Option<&str>) -> Tones {
        let seed = self.tint.now(ctx);
        if !self.look.glass {
            self.glass = Glass::default();
            return seed.tones();
        }
        match cover.filter(|_| self.look.changing) {
            Some(url) => self.glass.follow(ctx, url),
            None => self.glass.stay(ctx, seed),
        }
        Tones { menu: glass::over(0.05), menu_hot: glass::over(0.14), ..seed.on_glass() }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.take_events();
        self.clock.follow(&self.pb, ctx.input(|i| i.time));
        self.free_art(&ctx);
        self.auto_update(&ctx);
        self.fit = Fit::of(ctx.content_rect().width());
        let ready = matches!(self.phase, Phase::Ready);
        let stage = ready && self.stage.open;
        self.colour(&ctx, stage);
        if ready {
            self.shortcuts(&ctx);
            self.want_lyrics();
        }
        let window = egui::CentralPanel::no_frame();
        if stage {
            window.show(ui, |ui| self.stage_view(ui));
            if !self.stage.fullscreen {
                resize_edges(&ctx);
            }
            self.show_toasts(&ctx, ctx.content_rect());
        } else {
            resize_edges(&ctx);
            window.show(ui, |ui| if ready { self.shell(ui) } else { self.sign_in(ui) });
            focus_ring(&ctx);
            preview::menu(&ctx);
        }
        self.apply();
        self.stage.send_fullscreen(&ctx);
    }

    fn clear_color(&self, _: &egui::Visuals) -> [f32; 4] {
        tone().frame[0].to_normalized_gamma_f32()
    }

    fn on_exit(&mut self) {
        self.be.send(Cmd::Quit);
    }
}
