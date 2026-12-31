//! The settings file.

use super::data_dir;
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Client ID of the user's own Spotify developer app, used for Web API requests.
    pub client_id: String,
    /// Whether a Soloist API key has been handed to Soloist (the key itself is kept by Soloist).
    pub soloist_key: bool,
    /// Audio cache limit in GB.
    pub audio_cache_gb: u32,
    /// Last volume, 0..1, restored at startup.
    pub volume: f32,
    /// Shuffle on/off, remembered between runs.
    pub shuffle: bool,
    /// How Feather keeps itself up to date.
    pub updates: UpdateMode,
    /// Settings from before 0.5.1 had updates install on their own by default; they're moved
    /// to asking first once (this marks it done). Missing from older files, so false there.
    #[serde(default)]
    pub updates_ask_first: bool,
    /// After a song played on its own, keep playing similar songs.
    pub radio: bool,
    /// Home offers to connect Spotify's own home page (until "Not now").
    pub offer_connect: bool,
    /// The version whose news were read last (see `ui::onboarding`); none before the first.
    pub news_read: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateMode {
    /// Check now and then, download and install in the background; it applies on restart.
    Auto,
    /// Check now and then, and say when there's a new version; install only when asked.
    #[default]
    Notify,
    /// Only check when asked to.
    Off,
}

impl UpdateMode {
    pub const ALL: [UpdateMode; 3] = [UpdateMode::Notify, UpdateMode::Auto, UpdateMode::Off];
    pub fn label(self) -> &'static str {
        match self {
            UpdateMode::Auto => "Install automatically",
            UpdateMode::Notify => "Tell me first",
            UpdateMode::Off => "Don't check",
        }
    }
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            client_id: String::new(),
            soloist_key: false,
            audio_cache_gb: 2,
            volume: 0.6,
            shuffle: false,
            updates: UpdateMode::Notify,
            updates_ask_first: true,
            radio: true,
            offer_connect: true,
            news_read: String::new(),
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let mut s: Self = fs::read_to_string(data_dir().join("settings.json"))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        if !s.updates_ask_first {
            s.updates_ask_first = true;
            if s.updates == UpdateMode::Auto {
                s.updates = UpdateMode::Notify;
            }
            s.save();
        }
        s
    }
    pub fn save(&self) {
        let _ = fs::create_dir_all(data_dir());
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = fs::write(data_dir().join("settings.json"), s);
        }
    }
}

pub fn valid_client_id(s: &str) -> bool {
    s.len() == 32 && s.chars().all(|c| c.is_ascii_alphanumeric())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_settings_ask_before_updating() {
        let old: Settings = serde_json::from_str(r#"{"client_id":"x","updates":"Auto"}"#).unwrap();
        assert!(!old.updates_ask_first, "older files must go through the one-time move");
        assert_eq!(Settings::default().updates, UpdateMode::Notify);
    }
}
