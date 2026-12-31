//! What plays where, and starting it.

use super::{Api, urlencode};
use crate::{soloist::DEVICE_NAME, spotify::Device};
use anyhow::Result;
use reqwest::Method;
use serde_json::json;

impl Api {
    /// Soloist's id in the user's Spotify Connect device list.
    pub async fn device_id(&self) -> Option<String> {
        let v = self.get("/me/player/devices").await.ok()?;
        v.get("devices")?.as_array()?.iter().find_map(|d| {
            (d.get("name")?.as_str()? == DEVICE_NAME).then(|| d.get("id")?.as_str().map(|s| s.to_owned()))?
        })
    }

    /// The device playing, if any and if it isn't Feather's.
    pub async fn playing_device(&self) -> Result<Option<Device>> {
        let v = self.get("/me/player").await?;
        let Some(d) = v.get("device") else { return Ok(None) };
        let text = |k: &str| d.get(k).and_then(|x| x.as_str()).unwrap_or("").to_owned();
        let name = text("name");
        if name.is_empty() || name == DEVICE_NAME {
            return Ok(None);
        }
        Ok(Some(Device { name, kind: text("type").to_lowercase() }))
    }

    /// Start these songs on Soloist through the Web API: Soloist's own `play` only takes one.
    pub async fn start_playback(&self, device: Option<&str>, uris: &[String]) -> Result<()> {
        let url = match device {
            Some(d) => format!("/me/player/play?device_id={}", urlencode(d)),
            None => "/me/player/play".into(),
        };
        self.request(Method::PUT, &url, Some(json!({ "uris": uris }))).await?;
        Ok(())
    }
}
