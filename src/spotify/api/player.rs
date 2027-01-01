use super::{Api, urlencode};
use crate::{soloist::DEVICE_NAME, spotify::Device};
use anyhow::Result;
use reqwest::Method;
use serde_json::json;

impl Api {
    /// In the user's list of Connect devices
    pub async fn device_id(&self) -> Option<String> {
        let v = self.get("/me/player/devices").await.ok()?;
        v.get("devices")?.as_array()?.iter().find_map(|d| {
            (d.get("name")?.as_str()? == DEVICE_NAME).then(|| d.get("id")?.as_str().map(|s| s.to_owned()))?
        })
    }

    /// None if it's ours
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

    /// Through the Web API, because Soloist's own `play` only takes one song.
    pub async fn start_playback(&self, device: Option<&str>, uris: &[String]) -> Result<()> {
        let url = match device {
            Some(d) => format!("/me/player/play?device_id={}", urlencode(d)),
            None => "/me/player/play".into(),
        };
        self.request(Method::PUT, &url, Some(json!({ "uris": uris }))).await?;
        Ok(())
    }
}
