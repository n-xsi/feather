use super::{Backend, News};
use crate::{
    soloist::{self, Account, EngineEvent},
    spotify::{EngineState, Ev},
};
use anyhow::Result;
use std::time::{Duration, Instant};

/// Exit code for "this build is too old"
const OUTDATED: i32 = 10;
/// Logging in takes less than a second.
const LOGIN_MAX: Duration = Duration::from_secs(10);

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
        (self.account, self.logged_out) = (Account::default(), None);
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

    /// For when it's paired with the wrong account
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
            // the rest once it's logged in
            EngineEvent::Connected => self.engine.get_auth_state(),
            EngineEvent::Account(account) => {
                self.account = account;
                self.engine.get_auth_state();
            }
            EngineEvent::Report(v) => self.on_report(&v),
            EngineEvent::Closed => log::info!("soloist websocket closed"),
            // ignore one that was already replaced
            EngineEvent::Exited { generation, code, tail } if generation == self.engine.generation() => {
                self.on_exit(code, &tail).await;
            }
            EngineEvent::Exited { .. } => {}
        }
    }

    pub(super) fn on_logged_in(&mut self) {
        self.logged_out = None;
        if self.info.state != EngineState::Ready {
            log::info!("player: logged in");
            self.set_engine(EngineState::Ready);
            self.engine.get_state();
            self.engine.get_queue();
        }
    }

    pub(super) fn on_logged_out(&mut self) {
        let since = self.logged_out.get_or_insert_with(Instant::now).elapsed();
        let state = without_login(self.account, since);
        if self.info.state != state {
            log::info!("player: {state:?}");
            self.set_engine(state);
        }
    }

    /// Or Spotify keeps showing this as the device that plays, and then can't reach it.
    pub(super) async fn sign_off(&mut self) {
        if self.info.state == EngineState::Ready && !self.pb.elsewhere {
            self.engine.deactivate();
            tokio::time::sleep(Duration::from_millis(150)).await;
        }
    }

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

fn without_login(account: Account, since: Duration) -> EngineState {
    match account {
        Account::Missing => EngineState::Unpaired,
        _ if since < LOGIN_MAX => EngineState::Starting,
        Account::Saved => EngineState::Offline,
        Account::Unknown => EngineState::Unpaired,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn asks_to_pair_only_without_account() {
        let (soon, late) = (Duration::from_millis(600), LOGIN_MAX);
        assert_eq!(without_login(Account::Saved, soon), EngineState::Starting);
        assert_eq!(without_login(Account::Saved, late), EngineState::Offline);
        assert_eq!(without_login(Account::Missing, soon), EngineState::Unpaired);
        // if its output changes one day
        assert_eq!(without_login(Account::Unknown, soon), EngineState::Starting);
        assert_eq!(without_login(Account::Unknown, late), EngineState::Unpaired);
    }
}
