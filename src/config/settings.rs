use super::{Private, data_dir};
use serde::{Deserialize, Serialize};
use std::fs;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    /// Of the user's developer app
    pub client_id: String,
    /// Soloist has its key. It keeps the key itself, we don't.
    pub soloist_key: bool,
    pub audio_cache_gb: u32,
    /// 0..1
    pub volume: f32,
    pub shuffle: bool,
    pub updates: UpdateMode,
    /// Updates used to install on their own. Settings from before 0.5.1 are moved to asking, once.
    #[serde(default)]
    pub updates_ask_first: bool,
    /// Similar songs when the music ends. Up to 0.7.3 only after single songs, as "radio".
    #[serde(alias = "radio")]
    pub autoplay: bool,
    /// until "Not now"
    pub offer_connect: bool,
    /// see `ui::onboarding`
    pub news_read: String,
    pub private: Private,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum UpdateMode {
    Auto,
    #[default]
    Notify,
    /// Only checks by hand.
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
            autoplay: true,
            offer_connect: true,
            news_read: String::new(),
            private: Private::default(),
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
    fn old_settings_ask_first() {
        let old: Settings = serde_json::from_str(r#"{"client_id":"x","updates":"Auto"}"#).unwrap();
        assert!(!old.updates_ask_first, "older files must go through the one-time move");
        assert_eq!(Settings::default().updates, UpdateMode::Notify);
    }

    #[test]
    fn radio_is_autoplay_now() {
        let old: Settings = serde_json::from_str(r#"{"client_id":"x","radio":false}"#).unwrap();
        assert!(!old.autoplay && old.client_id == "x");
        let new = serde_json::to_string(&old).unwrap();
        assert!(!new.contains("radio") && !serde_json::from_str::<Settings>(&new).unwrap().autoplay);
    }
}
