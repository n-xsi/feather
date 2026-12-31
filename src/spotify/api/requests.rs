//! Sending requests: one at a time per permit, retried when Spotify is slow or unwell, and held
//! back when it asks for that.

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

    /// Spotify asked for a pause of `wait` seconds: hold back every request that long. An error
    /// when it's too long to wait for.
    fn back_off(&self, url: &str, wait: u64, tries: u64) -> Result<()> {
        log::warn!("429 on {url}, retry after {wait}s");
        let until = Instant::now() + Duration::from_secs(wait);
        {
            let mut blocked = self.blocked_until.lock().unwrap();
            *blocked = Some(blocked.map_or(until, |b| b.max(until)));
        }
        if wait > 120 {
            let min = wait / 60 + 1;
            return Err(anyhow!(
                "rate limited: Spotify's API quota for your developer app is used up; try again in {min} min"
            ));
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

    /// Follow `next` links, calling `each` per page, up to `max` items.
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

/// How many seconds an answer asks to wait before trying again.
pub fn retry_after(r: &Response) -> Option<u64> {
    r.headers().get("retry-after")?.to_str().ok()?.trim().parse().ok()
}

/// An error in words for the user.
pub fn short_err(e: &anyhow::Error) -> String {
    let s = format!("{e}");
    if s.starts_with("rate limited") {
        s
    } else if s.starts_with("403") {
        let what = s.split_whitespace().nth(1).unwrap_or("");
        format!("Spotify refused {what} (403). Details are in resona.log.")
    } else if s.contains("404") {
        "Not found.".into()
    } else if s.contains("network") {
        "Network error. Check your connection.".into()
    } else {
        s.chars().take(140).collect()
    }
}
