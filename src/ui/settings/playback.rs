use super::parts::{section, setting_row, toggle};
use crate::ui::{open::open_link, prelude::*};

impl App {
    pub(super) fn playback_settings(&mut self, ui: &mut Ui, s: &mut Settings) {
        section(ui, "", |ui| self.player_settings(ui));
        section(ui, "Listening", |ui| {
            setting_row(ui, "Autoplay", "Play similar songs when your music ends.", |ui| {
                toggle(ui, &mut s.autoplay, "Autoplay");
            });
            let desc = "Lossless, up to 24-bit/44.1 kHz. Spotify decides, so there's no setting for it. \
                        Your own files play as they are.";
            setting_row(ui, "Audio quality", desc, |_| {});
        });
    }

    fn player_settings(&mut self, ui: &mut Ui) {
        setting_row(ui, "Player", engine_status(&self.engine.state), |ui| {
            let (label, look) = match &self.engine.state {
                EngineState::Failed(_) => ("Try again", Look::Main),
                EngineState::Ready | EngineState::Unpaired | EngineState::Offline => ("Restart", Look::Soft),
                _ => return,
            };
            if btn(ui, label, look, true).clicked() {
                self.be.send(Cmd::RestartEngine);
            }
        });
        self.soloist_key_row(ui);
        let busy = matches!(self.engine.state, EngineState::Downloading | EngineState::Starting);
        let can = self.settings.soloist_key && !busy;
        let desc = "Open Spotify on your phone or PC, tap the devices icon and pick \"Feather\". You only \
                    have to do it once. Pair again to switch accounts.";
        setting_row(ui, "Your account", desc, |ui| {
            if btn(ui, "Pair again", Look::Soft, can).clicked() {
                self.be.send(Cmd::Repair);
            }
        });
        let desc = "Spotify's player stops working after 90 days. Feather downloads the new one by itself.";
        setting_row(ui, "Player updates", desc, |ui| {
            if btn(ui, "Update now", Look::Soft, can).clicked() {
                self.be.send(Cmd::UpdateEngine);
            }
        });
    }

    fn soloist_key_row(&mut self, ui: &mut Ui) {
        let (desc, hint) = if self.settings.soloist_key {
            ("Saved in Spotify's player. Feather doesn't keep it.", "Another key")
        } else {
            ("Spotify's player needs one. You need Premium to get it.", "Paste it here")
        };
        setting_row(ui, "Soloist key", desc, |ui| {
            let ok = self.settings_page.key.trim().len() >= 16;
            if btn(ui, "Save", if ok { Look::Main } else { Look::Soft }, ok).clicked() {
                self.be.send(Cmd::SaveSoloistKey(self.settings_page.key.trim().to_owned()));
                self.settings_page.key.clear();
            }
            let get = "Get a key";
            let room = ui.available_width() - button_w(ui, Lead::Nothing, get) - 8.0;
            plain_field(ui, &mut self.settings_page.key, hint, room.clamp(100.0, 180.0), true);
            if btn(ui, get, Look::Soft, true).clicked() {
                open_link(ui, config::SOLOIST_KEY_URL);
            }
        });
    }
}

fn engine_status(s: &EngineState) -> &str {
    match s {
        EngineState::Off => "Not running",
        EngineState::NeedKey => "Needs your Soloist key",
        EngineState::Downloading => "Downloading it from Spotify",
        EngineState::Starting => "Starting",
        EngineState::Unpaired => "Waiting for you to pick \"Feather\" in a Spotify app",
        EngineState::Offline => "No connection to Spotify, still trying",
        EngineState::Ready => "Ready",
        EngineState::Failed(e) => e,
    }
}
