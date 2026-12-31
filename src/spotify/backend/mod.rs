//! The backend task: owns the player engines and the queue, and answers the UI's commands.

mod account;
mod commands;
mod controls;
mod devices;
mod engine;
mod files;
mod listening;
mod playback;
mod queue;
mod radio;
mod reports;
mod steering;
mod storage;

use super::{
    Cmd, Device, EngineInfo, EngineState, Ev, Playback,
    api::{Api, short_err},
    edit,
};
use crate::{config::Settings, history::Played, lineup::Lineup, model::Track, soloist};
use anyhow::Result;
use devices::Away;
use eframe::egui;
use files::FilePlayer;
use listening::Listening;
use radio::Radio;
use std::{
    collections::HashMap,
    sync::mpsc::Sender,
    time::{Duration, Instant},
};
use steering::Steering;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

/// Index meaning "start anywhere": a random track when shuffle is on, else the first.
pub const ANY_INDEX: usize = usize::MAX;

/// How often to look after what nothing reports.
const TICK: Duration = Duration::from_secs(3);
/// Songs of the list being played that the UI is told about.
const UPCOMING_MAX: usize = 300;
const KNOWN_MAX: usize = 20_000;

/// News from work the backend has going on beside it.
enum News {
    TrackInfo(Box<Track>),
    /// A local file finished (or failed); the number says which play it was.
    FileEnded(u64, Option<String>),
    Paired(Result<()>),
    /// Radio songs for the lineup started as number `.0`.
    Radio(u64, Vec<Track>),
    /// Spotify's own recently played list, to fill in the history.
    Recent(Vec<Played>),
    /// Which device is playing.
    Device(Result<Option<Device>>),
}

pub struct Backend {
    api: Api,
    settings: Settings,
    /// Tasks and threads send their news here.
    tell: UnboundedSender<News>,
    news: UnboundedReceiver<News>,

    engine: soloist::Engine,
    engine_events: UnboundedReceiver<soloist::EngineEvent>,
    info: EngineInfo,
    /// When Soloist stopped by itself, lately.
    crashes: Vec<Instant>,
    /// Soloist reported it has nothing playing (the last song ended).
    idle: bool,

    /// What's playing, as the UI is told.
    pb: Playback,
    /// What plays next (see `lineup`).
    lineup: Lineup,
    /// Full track objects seen in lists, by URI; Soloist's own track info is sparser.
    known: HashMap<String, Track>,
    steering: Steering,
    away: Away,
    radio: Radio,
    files: FilePlayer,
    history: Listening,

    /// Last home refresh.
    home_at: Option<Instant>,
    /// Playlist changes, made one after another by `Api::edit_playlists`.
    edits: UnboundedSender<edit::Job>,
    /// Media keys and the desktop's player controls.
    #[cfg(target_os = "linux")]
    pub controls: Option<crate::mpris::Mpris>,
    #[cfg(target_os = "macos")]
    pub controls: Option<crate::now_playing::NowPlaying>,
}

impl Backend {
    /// Call this inside the runtime: it starts tasks.
    pub fn new(ctx: egui::Context, events: Sender<Ev>) -> Self {
        let settings = Settings::load();
        let api = Api::new(&settings.client_id, events, ctx);
        let (tell, news) = unbounded_channel();
        let (engine_tx, engine_events) = unbounded_channel();
        let (edits, jobs) = unbounded_channel();
        tokio::spawn(api.clone().edit_playlists(jobs));
        let pb = Playback { volume: settings.volume.clamp(0.0, 1.0), shuffle: settings.shuffle, ..Default::default() };
        Self {
            files: FilePlayer::start(tell.clone(), pb.volume),
            engine: soloist::Engine::new(engine_tx),
            history: Listening::load(),
            api,
            settings,
            tell,
            news,
            engine_events,
            info: EngineInfo::default(),
            crashes: Vec::new(),
            idle: false,
            pb,
            lineup: Lineup::default(),
            known: HashMap::new(),
            steering: Steering::default(),
            away: Away::default(),
            radio: Radio::default(),
            home_at: None,
            edits,
            #[cfg(any(target_os = "linux", target_os = "macos"))]
            controls: None,
        }
    }

    pub async fn run(mut self, mut commands: UnboundedReceiver<Cmd>) {
        self.emit(Ev::Settings(self.settings.clone()));
        self.startup().await;
        let mut tick = tokio::time::interval(TICK);
        loop {
            let wake = self.next_wake();
            tokio::select! {
                cmd = commands.recv() => match cmd {
                    None | Some(Cmd::Quit) => break,
                    Some(c) => self.handle(c).await,
                },
                Some(e) = self.engine_events.recv() => self.on_engine(e).await,
                Some(n) = self.news.recv() => self.on_news(n).await,
                _ = tokio::time::sleep_until(wake.into()) => self.on_wake().await,
                _ = tick.tick() => self.on_tick(),
            }
        }
        self.settings.save();
        self.engine.stop().await;
    }

    async fn on_news(&mut self, n: News) {
        match n {
            News::TrackInfo(t) => self.on_track_info(*t),
            News::FileEnded(run, error) => self.on_file_ended(run, error).await,
            News::Paired(r) => self.on_paired(r).await,
            News::Radio(batch, tracks) => self.on_radio(batch, tracks).await,
            News::Recent(plays) => self.on_recent(plays),
            News::Device(d) => self.on_device(d),
        }
    }

    fn on_tick(&mut self) {
        self.note_listen();
        self.note_elsewhere();
        self.check_device(false);
        if self.info.state == EngineState::Unpaired {
            self.engine.get_auth_state();
        }
    }

    fn emit(&self, ev: Ev) {
        self.api.emit(ev);
    }

    fn toast(&self, text: impl Into<String>) {
        self.api.toast(text);
    }

    /// Tell the UI, and the desktop's player controls, what's playing.
    fn emit_playback(&mut self) {
        if self.lineup.managed {
            let rest = self.lineup.rest();
            self.pb.queue = self.lineup.queue.clone();
            self.pb.upcoming = rest.iter().take(UPCOMING_MAX).map(|t| self.full(t)).collect();
            self.pb.radio = self.lineup.radio;
            self.pb.rest_total = rest.len();
        }
        self.pb.autoplay = self.radio.suggested.clone();
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if let Some(c) = &self.controls {
            c.update(&self.pb);
        }
        self.emit(Ev::Playback(self.pb.clone()));
    }

    /// The song with all its details, if a list had it.
    fn full(&self, t: &Track) -> Track {
        self.known.get(&t.uri).unwrap_or(t).clone()
    }

    fn remember(&mut self, t: &Track) {
        self.known.insert(t.uri.clone(), t.clone());
    }

    fn on_track_info(&mut self, t: Track) {
        if self.known.len() > KNOWN_MAX {
            self.known.clear();
        }
        self.remember(&t);
        if self.pb.track.as_ref().is_some_and(|c| c.uri == t.uri) {
            self.pb.track = Some(t);
            self.emit_playback();
        }
    }

    /// Ask Spotify for something in the background. The user is told if it fails.
    fn spawn<Fut>(&self, ask: impl FnOnce(Api) -> Fut)
    where
        Fut: Future<Output = Result<()>> + Send + 'static,
    {
        let api = self.api.clone();
        let asked = ask(api.clone());
        self.spawn_quiet(|_| async move { asked.await.inspect_err(|e| api.toast(short_err(e))) });
    }

    /// The same for what the user didn't ask for: failures are only logged.
    fn spawn_quiet<Fut>(&self, ask: impl FnOnce(Api) -> Fut)
    where
        Fut: Future<Output = Result<()>> + Send + 'static,
    {
        let asked = ask(self.api.clone());
        tokio::spawn(async move {
            if let Err(e) = asked.await {
                log::warn!("{e:#}");
            }
        });
    }
}
