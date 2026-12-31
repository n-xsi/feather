//! Music files on this PC, which Feather plays itself.

use super::{Backend, News};
use crate::{
    local::{self, Player, PlayerCmd},
    model::Track,
    spotify::{EngineState, Ev, Repeat},
};
use std::path::PathBuf;
use tokio::{sync::mpsc::UnboundedSender, task::spawn_blocking};

pub(super) struct FilePlayer {
    player: Player,
    /// The current track is a local file (Spotify's reports are ignored meanwhile).
    pub on: bool,
    /// Counts plays, to match "ended" reports to the play they belong to.
    run: u64,
    /// The file finished with nothing after it; play starts it again.
    done: bool,
}

impl FilePlayer {
    pub fn start(tell: UnboundedSender<News>, volume: f32) -> Self {
        let player = Player::start(move |run, error| {
            let _ = tell.send(News::FileEnded(run, error));
        });
        player.send(PlayerCmd::Volume(volume));
        Self { player, on: false, run: 0, done: false }
    }

    pub fn send(&self, c: PlayerCmd) {
        self.player.send(c);
    }

    fn play(&mut self, path: PathBuf, volume: f32) {
        self.on = true;
        self.done = false;
        self.run += 1;
        self.send(PlayerCmd::Volume(volume));
        self.send(PlayerCmd::Load(path, self.run));
    }

    /// Something else plays now.
    pub fn leave(&mut self) {
        if std::mem::take(&mut self.on) {
            self.send(PlayerCmd::Stop);
        }
    }
}

impl Backend {
    pub(super) fn start_file(&mut self, t: &Track, path: PathBuf) {
        if !self.files.on && self.pb.playing && self.info.state == EngineState::Ready {
            self.engine.pause();
        }
        self.new_play();
        self.show_started(t);
        self.files.play(path, self.pb.volume);
        self.emit_playback();
    }

    pub(super) async fn toggle_file(&mut self) {
        if self.files.done {
            if let Some(t) = self.pb.track.clone() {
                self.start_track(t).await;
            }
        } else if self.pb.playing {
            self.files.send(PlayerCmd::Pause);
            self.pb.pause();
        } else {
            self.files.send(PlayerCmd::Resume);
            self.pb.resume();
        }
        self.emit_playback();
    }

    pub(super) async fn on_file_ended(&mut self, run: u64, error: Option<String>) {
        if !self.files.on || run != self.files.run {
            return;
        }
        if let Some(e) = &error {
            let name = self.pb.track.as_ref().map(|t| t.name.as_str()).unwrap_or_default();
            log::warn!("local file \"{name}\": {e}");
            self.toast(format!("Couldn't play \"{name}\""));
        }
        let again = self.pb.repeat == Repeat::One && error.is_none();
        match if again { self.pb.track.clone() } else { self.lineup.advance() } {
            Some(t) => self.start_track(t).await,
            None => self.files_are_done(),
        }
    }

    /// The last one ended.
    pub(super) fn files_are_done(&mut self) {
        self.files.done = true;
        self.pb.playing = false;
        self.pb.set_position(0);
        self.emit_playback();
    }

    pub(super) fn scan_files(&self, folders: Vec<String>) {
        let api = self.api.clone();
        spawn_blocking(move || {
            let tracks = local::scan(&folders);
            log::info!("local files: {} tracks", tracks.len());
            api.emit(Ev::Local(tracks));
        });
    }
}
