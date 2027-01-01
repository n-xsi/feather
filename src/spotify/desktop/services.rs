use crate::spotify::{
    api::retry_after,
    auth::{Login, LoginFile, browser_login, stop_waiting},
    proto::Out,
};
use anyhow::{Result, anyhow};
use reqwest::{Client, Response, redirect::Policy};
use serde_json::Value;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::Duration,
};
use tokio::sync::Mutex;

const CLIENT_ID: &str = "65b708073fc0480ea92a077233ca87bd";

const SCOPES: &[&str] = &[
    "app-remote-control",
    "playlist-read-collaborative",
    "playlist-read-private",
    "streaming",
    "user-follow-read",
    "user-library-read",
    "user-read-email",
    "user-read-playback-state",
    "user-read-private",
    "user-read-recently-played",
    "user-top-read",
];

/// Lists the API hosts, nearest first
const RESOLVE: &str = "https://apresolve.spotify.com/v2?type=spclient";

const FALLBACK_HOST: &str = "https://spclient.wg.spotify.com";

/// Shared by all copies of `Api`
#[derive(Clone)]
pub struct Desktop {
    http: Client,
    login: Arc<Mutex<Login>>,
    hosts: Arc<Mutex<Vec<String>>>,
    waiting: Arc<AtomicBool>,
    /// So the home page isn't fetched twice at once
    pub(super) fetching: Arc<Mutex<()>>,
}

impl Desktop {
    pub fn load() -> Self {
        Self::with(Login::load(CLIENT_ID, SCOPES, LoginFile("desktop.json")), Vec::new())
    }

    pub(in crate::spotify) fn with(login: Login, hosts: Vec<String>) -> Self {
        let http = Client::builder()
            .user_agent(concat!("Feather/", env!("CARGO_PKG_VERSION")))
            // never follow a redirect with the token
            .redirect(Policy::none())
            .connect_timeout(Duration::from_secs(8))
            .timeout(Duration::from_secs(20))
            .build()
            .unwrap_or_default();
        Self {
            http,
            login: Arc::new(Mutex::new(login)),
            hosts: Arc::new(Mutex::new(hosts)),
            waiting: Default::default(),
            fetching: Default::default(),
        }
    }

    pub async fn connected(&self) -> bool {
        self.login.lock().await.exists()
    }

    pub async fn forget(&self) {
        self.login.lock().await.forget();
    }

    pub async fn sign_in(&self) -> Result<()> {
        if self.waiting.swap(true, Relaxed) {
            return Err(anyhow!("already signing in"));
        }
        let t = browser_login(CLIENT_ID.into(), SCOPES).await;
        self.waiting.store(false, Relaxed);
        let t = t?;
        if t.refresh_token.is_empty() {
            return Err(anyhow!("Spotify didn't return a login"));
        }
        self.login.lock().await.accept(t);
        Ok(())
    }

    pub async fn cancel(&self) {
        if self.waiting.load(Relaxed) {
            stop_waiting().await;
            // wait until the port is free again
            for _ in 0..20 {
                if !self.waiting.load(Relaxed) {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
        }
    }

    async fn token(&self) -> Result<String> {
        let login = self.login.clone();
        // in its own task, a renewal that's cut off would lose the login
        tokio::spawn(async move { login.lock().await.token().await }).await?
    }

    async fn hosts(&self) -> Vec<String> {
        let mut h = self.hosts.lock().await;
        if h.is_empty() {
            let found = async { self.http.get(RESOLVE).send().await?.error_for_status()?.json::<Value>().await };
            match found.await {
                Ok(v) => *h = api_hosts(&v),
                Err(e) => log::warn!("looking up Spotify's hosts: {e}"),
            }
            if h.is_empty() {
                // not cached, so the next request tries again
                return vec![FALLBACK_HOST.into()];
            }
        }
        h.clone()
    }

    async fn send(&self, url: String, token: String, body: Option<&Out>, accept: &str) -> reqwest::Result<Response> {
        let req = match body {
            Some(b) => self.http.post(url).header("Content-Type", "application/x-protobuf").body(b.0.clone()),
            None => self.http.get(url),
        };
        req.bearer_auth(token)
            .header("Accept", accept)
            .header("Accept-Language", "en")
            .header("App-Platform", "Linux")
            .send()
            .await
    }

    /// `None` if there's no such thing
    pub async fn call(&self, path: &str, body: Option<Out>) -> Result<Option<Vec<u8>>> {
        self.request(path, body, "application/x-protobuf").await
    }

    /// For the ones that choose the format themselves
    pub async fn call_any(&self, path: &str, body: Option<Out>) -> Result<Option<Vec<u8>>> {
        self.request(path, body, "*/*").await
    }

    /// Tries the next host if one fails.
    async fn request(&self, path: &str, body: Option<Out>, accept: &str) -> Result<Option<Vec<u8>>> {
        let hosts = self.hosts().await;
        let (mut host, mut renewed, mut waited) = (0, false, false);
        let mut last = anyhow!("no answer");
        for _ in 0..5 {
            let url = format!("{}{path}", hosts[host % hosts.len()]);
            let resp = match self.send(url, self.token().await?, body.as_ref(), accept).await {
                Ok(r) => r,
                Err(e) => {
                    last = network_error(e);
                    host += 1;
                    continue;
                }
            };
            let status = resp.status().as_u16();
            last = anyhow!("{status} from Spotify for {}", path.split('?').next().unwrap_or(path));
            match status {
                200..=299 => match resp.bytes().await {
                    Ok(b) => return Ok(Some(b.to_vec())),
                    Err(e) => {
                        last = network_error(e);
                        host += 1;
                    }
                },
                404 | 410 => return Ok(None),
                401 if !renewed => {
                    renewed = true;
                    self.login.lock().await.expire();
                }
                429 if !waited => {
                    waited = true;
                    let wait = retry_after(&resp).unwrap_or(2);
                    if wait > 10 {
                        return Err(last);
                    }
                    tokio::time::sleep(Duration::from_secs(wait.max(1))).await;
                }
                500..=599 => host += 1,
                _ => return Err(last),
            }
        }
        Err(last)
    }
}

/// Without the URL, it doesn't belong in logs.
fn network_error(e: reqwest::Error) -> anyhow::Error {
    anyhow!("network error: {}", e.without_url())
}

/// These get the token, so anything that isn't Spotify's is dropped.
pub(super) fn api_hosts(v: &Value) -> Vec<String> {
    let sp = &v["spclient"];
    let lists = [&sp["regional"], &sp["global"], sp];
    let mut out: Vec<String> = Vec::new();
    for a in lists.iter().filter_map(|l| l.as_array()).flatten().filter_map(|a| a.as_str()) {
        let (host, port) = a.rsplit_once(':').unwrap_or((a, "443"));
        let plain = host.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
        if port == "443" && plain && host.ends_with(".spotify.com") {
            let base = format!("https://{host}");
            if !out.contains(&base) {
                out.push(base);
            }
        }
    }
    out
}
