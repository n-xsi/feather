//! Soloist's life: getting it, starting it, pairing it, and starting it again when it stops.

use super::{Backend, News};
use crate::{
    soloist::{self, EngineEvent},
    spotify::{EngineState, Ev},
};
use anyhow::Result;
use std::time::{Duration, Instant};

/// What Soloist exits with when it wants a newer build of itself.
const OUTDATED: i32 = 10;

fn about_the_key(message: &str) -> bool {
    let m = message.to_lowercase();
    m.contains("api key") || m.contains("api-key")
}

impl Backend {
    pub(super) fn set_engine(&mut self, state: EngineState) {
        self.info.state = state;
        self.emit(Ev::Engine(self.info.clone()));
    }

    pub(super) async fn start_engine(&mut self, update: bool) {
        if !self.settings.soloist_key {
            return self.set_engine(EngineState::NeedKey);
        }
        if let Err(e) = self.ensure_binary(update).await {
            return self.set_engine(EngineState::Failed(format!("Couldn't download Soloist: {e}")));
        }
        self.set_engine(EngineState::Starting);
        let cache_mb = self.settings.audio_cache_gb.max(1) * 1024;
        if let Err(e) = self.engine.start(cache_mb, self.volume_percent()).await {
            let msg = e.to_string();
            log::warn!("soloist start failed: {msg}");
            if about_the_key(&msg) {
                self.need_key();
            } else {
                self.set_engine(EngineState::Failed(msg));
            }
        }
    }

    async fn ensure_binary(&mut self, update: bool) -> Result<()> {
        let missing = !soloist::exe().exists();
        if update || missing || soloist::needs_update().await {
            self.set_engine(EngineState::Downloading);
            if !missing {
                self.engine.stop().await;
            }
            soloist::download(&self.api.http).await?;
        }
        self.info.version = soloist::version().await.map(|v| v.0).unwrap_or_default();
        Ok(())
    }

    /// Soloist didn't like the key it has.
    fn need_key(&mut self) {
        self.settings.soloist_key = false;
        self.save_settings();
        self.set_engine(EngineState::NeedKey);
    }

    pub(super) async fn save_soloist_key(&mut self, key: &str) {
        if let Err(e) = self.ensure_binary(false).await {
            return self.set_engine(EngineState::Failed(format!("Couldn't download Soloist: {e}")));
        }
        self.engine.stop().await;
        match soloist::save_key(key).await {
            Ok(()) => {
                self.settings.soloist_key = true;
                self.save_settings();
                self.toast("Soloist key saved");
                self.start_engine(false).await;
            }
            Err(e) => {
                self.toast(format!("Soloist rejected the key: {e}"));
                self.set_engine(EngineState::NeedKey);
            }
        }
    }

    pub(super) async fn restart_engine(&mut self, update: bool) {
        self.crashes.clear();
        self.start_engine(update).await;
    }

    /// Pair with Spotify again, for when the account it's paired with isn't the right one.
    pub(super) async fn repair(&mut self) {
        if !self.settings.soloist_key {
            return self.set_engine(EngineState::NeedKey);
        }
        self.engine.stop().await;
        self.set_engine(EngineState::Unpaired);
        let tell = self.tell.clone();
        tokio::spawn(async move { tell.send(News::Paired(soloist::pair().await)) });
    }

    pub(super) async fn on_paired(&mut self, r: Result<()>) {
        match r {
            Ok(()) => self.toast("Paired with Spotify"),
            Err(e) => self.toast(format!("Pairing didn't finish: {e}")),
        }
        self.start_engine(false).await;
    }

    pub(super) async fn on_engine(&mut self, e: EngineEvent) {
        match e {
            EngineEvent::Connected => {
                self.engine.get_auth_state();
                self.engine.get_state();
                self.engine.get_queue();
            }
            EngineEvent::Report(v) => self.on_report(&v),
            EngineEvent::Closed => log::info!("soloist websocket closed"),
            // Unless it was replaced by another one since.
            EngineEvent::Exited { generation, code, tail } if generation == self.engine.generation() => {
                self.on_exit(code, &tail).await;
            }
            EngineEvent::Exited { .. } => {}
        }
    }

    /// Soloist stopped by itself: start it again, unless that's no use.
    async fn on_exit(&mut self, code: Option<i32>, tail: &str) {
        log::warn!("soloist exited with {code:?}: {tail}");
        self.pb.playing = false;
        self.emit_playback();
        if code == Some(OUTDATED) {
            self.toast("Updating Spotify Soloist…");
            return self.start_engine(true).await;
        }
        if about_the_key(tail) {
            return self.need_key();
        }
        self.crashes.retain(|t| t.elapsed() < Duration::from_secs(120));
        self.crashes.push(Instant::now());
        if self.crashes.len() > 3 {
            let last = tail.lines().last().unwrap_or("Soloist keeps stopping").to_owned();
            return self.set_engine(EngineState::Failed(last));
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
        self.start_engine(false).await;
    }
}
