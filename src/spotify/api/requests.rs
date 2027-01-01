use super::Api;
use crate::model;
use anyhow::{Context as _, Result, anyhow};
use reqwest::{Method, Response};
use serde::Deserialize;
use serde_json::Value;
use std::time::{Duration, Instant};

const API: &str = "https://api.spotify.com/v1";

impl Api {
    pub async fn request(&self, method: Method, url: &str, body: Option<Value>) -> Result<Value> {
        let full = if url.starts_with("http") { url.to_owned() } else { format!("{API}{url}") };
        let _permit = self.gate.acquire().await.map_err(|_| anyhow!("shutting down"))?;
        let mut tries = 0;
        loop {
            tries += 1;
            self.check_used_up(url)?;
            self.wait_if_blocked().await;
            let mut req = self.http.request(method.clone(), &full).bearer_auth(self.token().await?);
            if let Some(b) = &body {
                req = req.json(b);
            } else if method != Method::GET {
                req = req.header("Content-Length", "0");
            }
            let resp = match req.send().await {
                Ok(r) => r,
                Err(e) if tries < 3 => {
                    log::warn!("network error on {url}: {e}");
                    tokio::time::sleep(Duration::from_millis(600 * tries)).await;
                    continue;
                }
                Err(e) => return Err(e).context("network error"),
            };
            match resp.status().as_u16() {
                200..=299 => {
                    let text = resp.text().await.unwrap_or_default();
                    return Ok(serde_json::from_str(&text).unwrap_or(Value::Null));
                }
                429 => self.back_off(url, retry_after(&resp).unwrap_or(5).max(1), tries)?,
                500 | 502..=504 if tries < 4 => tokio::time::sleep(Duration::from_millis(500 * tries)).await,
                401 if tries < 2 => self.login.lock().await.expire(),
                status => {
                    let text = resp.text().await.unwrap_or_default();
                    return Err(anyhow!("{status} {url}: {}", text.chars().take(200).collect::<String>()));
                }
            }
        }
    }

    async fn wait_if_blocked(&self) {
        let until = *self.blocked_until.lock().unwrap();
        if let Some(u) = until {
            tokio::time::sleep(u.saturating_duration_since(Instant::now())).await;
        }
    }

    fn check_used_up(&self, url: &str) -> Result<()> {
        let until = self.used_up.lock().unwrap().get(&kind(url)).copied();
        let left = until.map_or(Duration::ZERO, |u| u.saturating_duration_since(Instant::now()));
        if left.is_zero() {
            return Ok(());
        }
        let min = left.as_secs() / 60 + 1;
        Err(anyhow!("rate limited: your developer app used up its quota for now, try again in {min} min"))
    }

    /// `wait` is in seconds. Short ones pause everything. Long ones can be hours, but are only for
    /// one kind of request: those fail until then and the rest goes on.
    fn back_off(&self, url: &str, wait: u64, tries: u64) -> Result<()> {
        log::warn!("429 on {url}, retry after {wait}s");
        let until = Instant::now() + Duration::from_secs(wait);
        if wait > 120 {
            self.used_up.lock().unwrap().insert(kind(url), until);
            return self.check_used_up(url);
        }
        {
            let mut blocked = self.blocked_until.lock().unwrap();
            *blocked = Some(blocked.map_or(until, |b| b.max(until)));
        }
        if tries >= 6 {
            return Err(anyhow!("rate limited: Spotify asked to wait {wait}s"));
        }
        if wait >= 10 && tries == 1 {
            self.toast(format!("Spotify asked us to slow down. Retrying in {wait}s."));
        }
        Ok(())
    }

    pub async fn get(&self, url: &str) -> Result<Value> {
        self.request(Method::GET, url, None).await
    }

    /// Follows `next`, up to `max` items.
    pub async fn pages<T: for<'de> Deserialize<'de>>(
        &self,
        mut url: String,
        wrap: Option<&str>,
        max: usize,
        mut each: impl FnMut(Vec<T>, bool),
    ) -> Result<()> {
        let mut seen = 0;
        loop {
            let v = self.get(&url).await?;
            let p = model::page::<T>(&v, wrap);
            seen += p.items.len();
            let done = p.next.is_none() || seen >= max;
            each(p.items, done);
            match p.next {
                Some(n) if !done => url = n,
                _ => return Ok(()),
            }
        }
    }
}

/// The path without ids
fn kind(url: &str) -> String {
    let path = url.trim_start_matches(API).split('?').next().unwrap_or_default();
    let is_id = |part: &&str| part.len() == 22 && part.bytes().all(|b| b.is_ascii_alphanumeric());
    path.split('/').filter(|part| !is_id(part)).collect::<Vec<_>>().join("/")
}

/// In seconds
pub fn retry_after(r: &Response) -> Option<u64> {
    r.headers().get("retry-after")?.to_str().ok()?.trim().parse().ok()
}

pub fn short_err(e: &anyhow::Error) -> String {
    let s = format!("{e}");
    if s.starts_with("rate limited") {
        s
    } else if s.starts_with("403") {
        let what = s.split_whitespace().nth(1).unwrap_or("");
        format!("Spotify refused {what} (403). Details are in feather.log.")
    } else if s.contains("404") {
        "Not found.".into()
    } else if s.contains("network") {
        "Network error. Check your connection.".into()
    } else {
        s.chars().take(140).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::spotify::{
        auth::{Login, LoginFile},
        desktop::Desktop,
    };
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering::SeqCst},
        mpsc,
    };
    use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};

    fn api() -> Api {
        Api {
            http: Default::default(),
            login: Arc::new(Login::for_test("test").into()),
            me_id: Default::default(),
            gate: Arc::new(tokio::sync::Semaphore::new(1)),
            blocked_until: Default::default(),
            used_up: Default::default(),
            playlist_locks: Default::default(),
            desktop: Desktop::with(Login::for_test("test"), Vec::new()),
            events: mpsc::channel().0,
            ctx: Default::default(),
        }
    }

    /// A fake Spotify that refuses releases for hours. Also returns how often it did.
    async fn serve() -> (String, Arc<AtomicUsize>) {
        let l = tokio::net::TcpListener::bind(("127.0.0.1", 0)).await.unwrap();
        let at = format!("http://{}", l.local_addr().unwrap());
        let refused = Arc::new(AtomicUsize::new(0));
        let count = refused.clone();
        tokio::spawn(async move {
            while let Ok((mut s, _)) = l.accept().await {
                let mut buf = [0; 4096];
                let n = s.read(&mut buf).await.unwrap();
                let status = if String::from_utf8_lossy(&buf[..n]).contains("/albums?") {
                    count.fetch_add(1, SeqCst);
                    "429 Too Many Requests\r\nRetry-After: 55201"
                } else {
                    "200 OK"
                };
                let answer = format!("HTTP/1.1 {status}\r\nContent-Length: 2\r\nConnection: close\r\n\r\n{{}}");
                s.write_all(answer.as_bytes()).await.unwrap();
            }
        });
        (at, refused)
    }

    #[tokio::test]
    async fn rate_limit_per_kind() {
        let (api, (at, refused)) = (api(), serve().await);
        let artist = |id: &str| format!("{at}/artists/{id}");
        for id in ["7tYKF4w9nC0nq9CsPZTHyP", "4V8LLVI7PbaPR0K2TGSxFF"] {
            let e = api.get(&format!("{}/albums?offset=0", artist(id))).await.unwrap_err();
            assert_eq!(short_err(&e).split(':').next(), Some("rate limited"));
        }
        assert_eq!(refused.load(SeqCst), 1, "asked again before the time is up");
        let other = artist("4V8LLVI7PbaPR0K2TGSxFF");
        let other = tokio::time::timeout(Duration::from_secs(5), api.get(&other)).await;
        assert!(other.expect("held back too").is_ok());
    }

    #[tokio::test]
    async fn services_are_optional() {
        let on = api();
        assert_eq!(on.ask_services("test", 5, async { Ok(1) }).await, Some(1));
        assert_eq!(on.ask_services("test", 5, async { Err::<u8, _>(anyhow!("503")) }).await, None);
        assert_eq!(on.ask_services("test", 0, std::future::pending::<Result<u8>>()).await, None);
        let off = Desktop::with(Login::load("", &[], LoginFile("test.json")), Vec::new());
        let off = Api { desktop: off, ..api() };
        assert_eq!(off.ask_services("test", 5, async { Ok(1) }).await, None);
    }

    #[test]
    fn url_kinds() {
        let releases = kind("/artists/7tYKF4w9nC0nq9CsPZTHyP/albums?limit=10&offset=0");
        assert_eq!(kind(&format!("{API}/artists/4V8LLVI7PbaPR0K2TGSxFF/albums?limit=10&offset=10")), releases);
        assert_ne!(kind("/artists/4V8LLVI7PbaPR0K2TGSxFF"), releases);
        assert_ne!(kind("/me/albums?limit=50"), releases);
    }
}
