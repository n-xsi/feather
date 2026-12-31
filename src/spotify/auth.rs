//! Sign-in: the browser OAuth flow, and logins kept on disk.

use crate::config::{self, REDIRECT_URI};
use anyhow::{Result, anyhow};
use librespot_oauth::{OAuthClient, OAuthClientBuilder, OAuthToken};
use serde::{Deserialize, Serialize};
use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

/// What the Web API login may do.
pub const WEB_SCOPES: &[&str] = &[
    "user-read-private",
    "user-read-email",
    "playlist-read-private",
    "playlist-read-collaborative",
    "playlist-modify-private",
    "playlist-modify-public",
    "user-library-read",
    "user-library-modify",
    "user-follow-read",
    "user-top-read",
    "user-read-recently-played",
    "user-read-playback-state",
    "user-modify-playback-state",
    "user-read-currently-playing",
];

const LOGIN_PAGE: &str = r#"<!doctype html><html><head><meta charset="utf-8"><title>Resona</title></head>
<body style="margin:0;height:100vh;display:grid;place-items:center;background:#121015;color:#EEEAF2;font-family:'Segoe UI Variable Display','Segoe UI',sans-serif">
<div style="text-align:center"><div style="font-size:28px;font-weight:600;color:#B69CF5">Done</div>
<div style="margin-top:8px;color:#A39BAD">You can close this tab and go back to Resona.</div></div></body></html>"#;

/// The file a login is kept in, in the settings folder.
#[derive(Clone, Copy)]
pub struct LoginFile(pub &'static str);

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    client_id: String,
    refresh_token: String,
}

impl LoginFile {
    fn path(self) -> PathBuf {
        config::data_dir().join(self.0)
    }

    /// The saved login's refresh token, empty if there's none for this app.
    fn load(self, client_id: &str) -> String {
        let saved = std::fs::read_to_string(self.path()).ok().and_then(|s| serde_json::from_str::<Saved>(&s).ok());
        saved.filter(|s| s.client_id == client_id).map(|s| s.refresh_token).unwrap_or_default()
    }

    fn save(self, client_id: &str, refresh_token: &str) {
        let _ = std::fs::create_dir_all(config::data_dir());
        let saved = Saved { client_id: client_id.to_owned(), refresh_token: refresh_token.to_owned() };
        if let Ok(s) = serde_json::to_string(&saved) {
            let _ = config::write_private(&self.path(), &s);
        }
    }
}

/// A login to one of Spotify's apps, renewed when it runs out.
pub struct Login {
    pub client_id: String,
    scopes: &'static [&'static str],
    file: LoginFile,
    refresh: String,
    access: String,
    expires: Option<Instant>,
}

impl Login {
    /// The login kept in `file`, if there's one for this app.
    pub fn load(client_id: &str, scopes: &'static [&'static str], file: LoginFile) -> Self {
        let refresh = file.load(client_id);
        Self { client_id: client_id.to_owned(), scopes, file, refresh, access: String::new(), expires: None }
    }

    /// One that's good for an hour with this access token.
    #[cfg(test)]
    pub fn for_test(access: &str) -> Self {
        let expires = Some(Instant::now() + Duration::from_secs(3600));
        let file = LoginFile("test.json");
        Self { client_id: "test".into(), scopes: &[], file, refresh: "test".into(), access: access.into(), expires }
    }

    /// Whether there's a login at all; Spotify may still have ended it.
    pub fn exists(&self) -> bool {
        !self.refresh.is_empty() && !self.client_id.is_empty()
    }

    /// Use what the browser came back with, now and from the next start on.
    pub fn accept(&mut self, t: OAuthToken) {
        self.refresh = t.refresh_token;
        self.access = t.access_token;
        self.expires = Some(t.expires_at);
        self.file.save(&self.client_id, &self.refresh);
    }

    /// Forget the login, here and on disk.
    pub fn forget(&mut self) {
        self.refresh.clear();
        self.access.clear();
        self.expires = None;
        let _ = std::fs::remove_file(self.file.path());
    }

    /// Get a new access token next time, though this one should still work.
    pub fn expire(&mut self) {
        self.access.clear();
    }

    /// An access token, renewed if the last one has run out. Forgets the login when Spotify says
    /// it's gone (revoked, or the app changed).
    pub async fn token(&mut self) -> Result<String> {
        let soon = Instant::now() + Duration::from_secs(60);
        if !self.access.is_empty() && self.expires.is_some_and(|e| e > soon) {
            return Ok(self.access.clone());
        }
        if !self.exists() {
            return Err(anyhow!("not signed in"));
        }
        let client = oauth_client(&self.client_id, self.scopes, false)?;
        match client.refresh_token_async(&self.refresh).await {
            Ok(new) => {
                self.access = new.access_token;
                self.expires = Some(new.expires_at);
                if !new.refresh_token.is_empty() && new.refresh_token != self.refresh {
                    self.refresh = new.refresh_token;
                    self.file.save(&self.client_id, &self.refresh);
                }
                Ok(self.access.clone())
            }
            Err(e) => {
                let msg = e.to_string();
                if msg.contains("invalid_grant") || msg.contains("invalid_client") {
                    self.forget();
                }
                Err(anyhow!("Couldn't refresh the Spotify login: {msg}"))
            }
        }
    }
}

fn oauth_client(client_id: &str, scopes: &[&str], open: bool) -> Result<OAuthClient> {
    let mut b = OAuthClientBuilder::new(client_id, REDIRECT_URI, scopes.to_vec()).with_custom_message(LOGIN_PAGE);
    if open {
        b = b.open_in_browser();
    }
    b.build().map_err(|e| anyhow!("{e}"))
}

/// Sign in through the browser.
pub async fn browser_login(client_id: String, scopes: &'static [&'static str]) -> Result<OAuthToken> {
    let got = tokio::time::timeout(
        Duration::from_secs(300),
        tokio::task::spawn_blocking(move || {
            oauth_client(&client_id, scopes, true)?.get_access_token().map_err(|e| anyhow!("{e}"))
        }),
    )
    .await;
    match got {
        Ok(Ok(r)) => r,
        Ok(Err(e)) => Err(anyhow!("{e}")),
        Err(_) => {
            stop_waiting().await;
            Err(anyhow!("Timed out waiting for the browser."))
        }
    }
}

/// End a `browser_login` that's waiting for the browser, by answering it without a login. Left
/// alone it would keep the port, and the next login couldn't start.
pub async fn stop_waiting() {
    use tokio::io::AsyncWriteExt as _;
    if let Ok(mut s) = tokio::net::TcpStream::connect(("127.0.0.1", 8898)).await {
        let _ = s.write_all(b"GET /login HTTP/1.1\r\n\r\n").await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Waits for a login (without opening the browser) and cancels it, twice: the second can only
    /// listen if the first has let go of the port.
    #[tokio::test]
    #[ignore = "listens on the login port"]
    async fn a_cancelled_login_frees_the_port() {
        for _ in 0..2 {
            let wait = tokio::task::spawn_blocking(|| {
                oauth_client("test", &["streaming"], false)
                    .unwrap()
                    .get_access_token()
                    .map(|_| ())
                    .map_err(|e| e.to_string())
            });
            tokio::time::sleep(Duration::from_millis(300)).await;
            assert!(!wait.is_finished(), "it isn't listening: {:?}", wait.await);
            stop_waiting().await;
            let ended = tokio::time::timeout(Duration::from_secs(3), wait).await.expect("still waiting").unwrap();
            assert!(ended.is_err());
        }
    }
}
