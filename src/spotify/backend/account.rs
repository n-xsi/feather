use super::Backend;
use crate::{
    config::{self, REDIRECT_URI, Settings},
    spotify::{
        DesktopState, EngineState, Ev, Playback,
        auth::{WEB_SCOPES, browser_login},
    },
};
use std::time::Instant;

impl Backend {
    pub(super) async fn startup(&mut self) {
        if self.settings.client_id.is_empty() {
            return self.emit(Ev::NeedSetup);
        }
        if !self.api.signed_in().await {
            return self.emit(Ev::NeedLogin);
        }
        self.after_login().await;
    }

    async fn after_login(&mut self) {
        self.emit(Ev::Ready(config::load_json("me").unwrap_or_default()));
        if let Some(l) = config::load_json("library") {
            self.emit(Ev::Library(l));
        }
        if let Some(m) = config::load_json("library-more") {
            self.emit(Ev::LibraryMore(m));
        }
        if let Some(h) = config::load_json("home") {
            self.emit(Ev::Home(h));
        }
        if self.api.desktop.connected().await {
            self.emit(Ev::Desktop(DesktopState::On));
        }
        self.spawn_quiet(|a| async move { a.home_shelves().await });
        self.spawn(|a| async move { a.me().await });
        self.spawn(|a| async move { a.library().await });
        self.home_at = Some(Instant::now());
        self.load_home();
        self.emit_playback();
        self.start_engine(false).await;
    }

    pub(super) async fn login(&mut self) {
        if self.settings.client_id.is_empty() {
            return self.emit(Ev::NeedSetup);
        }
        self.emit(Ev::LoggingIn("Approve Feather in your browser".into()));
        match browser_login(self.settings.client_id.clone(), WEB_SCOPES).await {
            Ok(t) => {
                self.api.sign_in(t).await;
                self.after_login().await;
            }
            Err(e) => {
                let mut msg = e.to_string();
                if msg.contains("redirect") || msg.to_lowercase().contains("invalid_client") {
                    msg += &format!(
                        ". Check the Client ID and that the redirect URI {REDIRECT_URI} is added to your app."
                    );
                }
                self.emit(Ev::LoginFailed(msg));
            }
        }
    }

    pub(super) async fn logout(&mut self) {
        self.engine.pause();
        self.sign_off().await;
        self.engine.stop().await;
        self.api.sign_out().await;
        self.api.desktop.cancel().await;
        self.desktop_logout().await;
        config::clear_dir(&config::json_dir());
        self.pb = Playback { volume: self.pb.volume, ..Default::default() };
        self.emit_playback();
        self.set_engine(EngineState::Off);
        self.emit(Ev::NeedLogin);
    }

    /// In the background, so everything else works while the browser is open.
    pub(super) fn desktop_login(&self) {
        self.emit(Ev::Desktop(DesktopState::Waiting));
        let api = self.api.clone();
        tokio::spawn(async move {
            match api.desktop.sign_in().await {
                Ok(()) => {
                    api.emit(Ev::Desktop(DesktopState::On));
                    let (home, library) = tokio::join!(api.home_shelves(), api.my_playlists());
                    if let Err(e) = library {
                        log::warn!("{e:#}");
                    }
                    if let Err(e) = home {
                        log::warn!("{e:#}");
                        api.toast("Connected, but Spotify's home page didn't load.");
                    }
                }
                Err(e) => {
                    log::warn!("extra sign-in: {e:#}");
                    api.emit(Ev::Desktop(DesktopState::Off));
                    api.toast("Spotify wasn't connected.");
                }
            }
        });
    }

    pub(super) fn desktop_cancel(&self) {
        let desktop = self.api.desktop.clone();
        tokio::spawn(async move { desktop.cancel().await });
    }

    pub(super) async fn desktop_logout(&self) {
        self.api.desktop.forget().await;
        config::remove_json("shelves");
        self.emit(Ev::Desktop(DesktopState::Off));
    }

    pub(super) async fn apply_settings(&mut self, new: Settings) {
        // these change here, so the UI's copy can be old
        let Settings { volume, shuffle, .. } = self.settings;
        let old = std::mem::replace(&mut self.settings, Settings { volume, shuffle, ..new });
        self.save_settings();
        self.engine.keep_private(self.settings.private.on());
        if self.settings.client_id != old.client_id {
            self.api.set_client_id(&self.settings.client_id).await;
            self.engine.stop().await;
            self.set_engine(EngineState::Off);
            return self.emit(Ev::NeedLogin);
        }
        if self.settings.audio_cache_gb != old.audio_cache_gb && self.engine.running() {
            self.start_engine(false).await;
        }
    }

    pub(super) fn save_settings(&self) {
        self.settings.save();
        self.emit(Ev::Settings(self.settings.clone()));
    }
}
