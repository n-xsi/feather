//! Spotify Web API client: requests, paging, rate-limit backoff, and parsing into `model` types.

mod artist;
mod collections;
mod home;
mod library;
mod player;
mod requests;
mod soloist_items;
mod uri;

pub use library::CHECK_MAX;
pub use requests::{retry_after, short_err};
pub use soloist_items::track_of;
pub use uri::{context_key, uri_id, urlencode};

use super::{
    Ev,
    auth::{Login, LoginFile, WEB_SCOPES},
    desktop::Desktop,
};
use crate::{config, model::Me};
use anyhow::Result;
use eframe::egui;
use librespot_oauth::OAuthToken;
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, mpsc::Sender},
    time::{Duration, Instant},
};
use tokio::sync::{Mutex as AsyncMutex, Semaphore};

/// Concurrent Web API requests.
const PARALLEL: usize = 3;

#[derive(Clone)]
pub struct Api {
    pub http: reqwest::Client,
    login: Arc<AsyncMutex<Login>>,
    me_id: Arc<Mutex<String>>,
    gate: Arc<Semaphore>,
    /// While set and in the future, no request is sent (Spotify asked us to back off).
    blocked_until: Arc<Mutex<Option<Instant>>>,
    /// Kinds of requests Spotify refuses for longer than that, and until when.
    used_up: Arc<Mutex<HashMap<String, Instant>>>,
    /// Held per playlist while it's loaded or changed, so a load that began before a change
    /// can't put the old songs back.
    playlist_locks: Arc<Mutex<HashMap<String, Arc<AsyncMutex<()>>>>>,
    /// Spotify's own services, for what the Web API leaves out.
    pub desktop: Desktop,
    events: Sender<Ev>,
    ctx: egui::Context,
}

impl Api {
    pub fn new(client_id: &str, events: Sender<Ev>, ctx: egui::Context) -> Self {
        let login = Login::load(client_id, WEB_SCOPES, LoginFile("webapi.json"));
        let me = config::load_json::<Me>("me").unwrap_or_default();
        Self {
            http: reqwest::Client::builder().timeout(Duration::from_secs(20)).build().unwrap_or_default(),
            login: Arc::new(AsyncMutex::new(login)),
            me_id: Arc::new(Mutex::new(me.id)),
            gate: Arc::new(Semaphore::new(PARALLEL)),
            blocked_until: Default::default(),
            used_up: Default::default(),
            playlist_locks: Default::default(),
            desktop: Desktop::load(),
            events,
            ctx,
        }
    }

    /// Tell the UI something.
    pub fn emit(&self, ev: Ev) {
        let _ = self.events.send(ev);
        self.ctx.request_repaint();
    }

    /// Tell the user something, in a line at the bottom of the window.
    pub fn toast(&self, text: impl Into<String>) {
        self.emit(Ev::Toast(text.into()));
    }

    pub async fn signed_in(&self) -> bool {
        self.login.lock().await.exists()
    }

    pub async fn sign_in(&self, t: OAuthToken) {
        self.login.lock().await.accept(t);
    }

    pub async fn sign_out(&self) {
        self.login.lock().await.forget();
    }

    /// Use another developer app from now on. It needs a login of its own.
    pub async fn set_client_id(&self, id: &str) {
        let mut login = self.login.lock().await;
        login.client_id = id.to_owned();
        login.forget();
    }

    async fn token(&self) -> Result<String> {
        let mut login = self.login.lock().await;
        let token = login.token().await;
        if token.is_err() && !login.exists() {
            self.emit(Ev::NeedLogin);
        }
        token
    }
}
