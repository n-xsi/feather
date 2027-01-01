//! The backend task. Owns the players and the queue.

mod account;
mod commands;
mod controls;
mod devices;
mod engine;
mod files;
mod listening;
mod playback;
mod queue;
mod reports;
mod similar;
mod steering;
mod storage;

use super::{
    Cmd, Device, EngineInfo, EngineState, Ev, Playback,
    api::{Api, short_err},
    edit,
};
use crate::{
    config::Settings,
    history::Played,
    lineup::Lineup,
    model::Track,
    soloist::{self, Account},
};
use anyhow::Result;
use devices::Away;
use eframe::egui;
use files::FilePlayer;
use listening::Listening;
use similar::Similar;
use std::{
    collections::HashMap,
    sync::mpsc::Sender,
    time::{Duration, Instant},
};
use steering::Steering;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};

/// A random song with shuffle on, else the first
pub const ANY_INDEX: usize = usize::MAX;

/// For things nobody reports
const TICK: Duration = Duration::from_secs(3);
/// The UI doesn't need the whole list.
const UPCOMING_MAX: usize = 300;
const KNOWN_MAX: usize = 20_000;

/// From tasks and threads
enum News {
    TrackInfo(Box<Track>),
    /// Which play, and the error if there was one
    FileEnded(u64, Option<String>),
    Paired(Result<()>),
    /// From the search with this number
    Similar(u64, Vec<Track>),
    Recent(Vec<Played>),
    Device(Result<Option<Device>>),
}

pub struct Backend {
    api: Api,
    settings: Settings,
    tell: UnboundedSender<News>,
    news: UnboundedReceiver<News>,

    engine: soloist::Engine,
    engine_events: UnboundedReceiver<soloist::EngineEvent>,
    info: EngineInfo,
    account: Account,
    /// Since when it isn't logged in
    logged_out: Option<Instant>,
    crashes: Vec<Instant>,
    /// Nothing to play, the last song has ended
    idle: bool,

    pb: Playback,
    lineup: Lineup,
    /// By URI. Soloist's own track info has less.
    known: HashMap<String, Track>,
    steering: Steering,
    away: Away,
    similar: Similar,
    files: FilePlayer,
    history: Listening,

    home_at: Option<Instant>,
    /// To `Api::edit_playlists`
    edits: UnboundedSender<edit::Job>,
    #[cfg(target_os = "linux")]
    pub controls: Option<crate::mpris::Mpris>,
    #[cfg(target_os = "macos")]
    pub controls: Option<crate::now_playing::NowPlaying>,
}

impl Backend {
    /// Needs the runtime, it starts tasks.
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
            engine: soloist::Engine::new(engine_tx, settings.private.on()),
            history: Listening::load(),
            api,
            settings,
            tell,
            news,
            engine_events,
            info: EngineInfo::default(),
            account: Account::default(),
            logged_out: None,
            crashes: Vec::new(),
            idle: false,
            pb,
            lineup: Lineup::default(),
            known: HashMap::new(),
            steering: Steering::default(),
            away: Away::default(),
            similar: Similar::default(),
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
        self.sign_off().await;
    }

    async fn on_news(&mut self, n: News) {
        match n {
            News::TrackInfo(t) => self.on_track_info(*t),
            News::FileEnded(run, error) => self.on_file_ended(run, error).await,
            News::Paired(r) => self.on_paired(r).await,
            News::Similar(batch, tracks) => self.on_similar(batch, tracks).await,
            News::Recent(plays) => self.on_recent(plays),
            News::Device(d) => self.on_device(d),
        }
    }

    fn on_tick(&mut self) {
        self.note_listen();
        self.check_start();
        self.note_elsewhere();
        self.check_device(false);
        if matches!(self.info.state, EngineState::Starting | EngineState::Unpaired | EngineState::Offline) {
            self.engine.get_auth_state();
        }
    }

    fn emit(&self, ev: Ev) {
        self.api.emit(ev);
    }

    fn toast(&self, text: impl Into<String>) {
        self.api.toast(text);
    }

    fn emit_playback(&mut self) {
        if self.lineup.managed {
            self.pb.queue = self.lineup.queue.clone();
            self.pb.upcoming = self.lineup.rest().take(UPCOMING_MAX).map(|t| self.full(t)).collect();
            self.pb.rest_total = self.lineup.rest().count();
            self.pb.similar = if self.pb.upcoming.is_empty() { self.looking() } else { self.lineup.on_similar() };
            self.pb.started_from = self.lineup.started_from().map(|t| t.name.clone());
        }
        self.pb.locked = !self.lineup.managed;
        #[cfg(any(target_os = "linux", target_os = "macos"))]
        if let Some(c) = &self.controls {
            c.update(&self.pb);
        }
        self.emit(Ev::Playback(self.pb.clone()));
    }

    /// For names and ids in the log
    fn unless_private<'a>(&self, what: &'a str) -> &'a str {
        if self.settings.private.on() { "(private)" } else { what }
    }

    /// With all its details, if a list had it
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

    /// Shows the user if it fails.
    fn spawn<Fut>(&self, ask: impl FnOnce(Api) -> Fut)
    where
        Fut: Future<Output = Result<()>> + Send + 'static,
    {
        let api = self.api.clone();
        let asked = ask(api.clone());
        self.spawn_quiet(|_| async move { asked.await.inspect_err(|e| api.toast(short_err(e))) });
    }

    /// Only logs errors, for things the user didn't ask for.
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
