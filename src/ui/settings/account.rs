use super::parts::{section, setting_row};
use crate::ui::{open::open_link, prelude::*};

/// For Home and Settings
pub const CONNECT_INFO: &str = "Adds Spotify's home page, its own playlists (Daily Mix, Discover Weekly, New Music \
    Friday), artist banners, lyrics and similar songs. It's a second sign-in, with the ID of Spotify's desktop app. \
    Spotify doesn't support this. It can stop working at any time, and Spotify could act against your account.";

impl App {
    pub(super) fn account_settings(&mut self, ui: &mut Ui) {
        let me = self.me.clone().unwrap_or_default();
        section(ui, "", |ui| {
            let name = if me.display_name.is_empty() { "Signed in" } else { &me.display_name };
            setting_row(ui, name, &me.plan(), |ui| {
                if btn(ui, "Log out", Look::Soft, true).clicked() {
                    self.be.send(Cmd::Logout);
                }
            });
            let desc = match self.desktop {
                DesktopState::On => {
                    "Connected. You have Spotify's shelves and playlists, artist banners, lyrics and similar songs."
                }
                DesktopState::Waiting => "Waiting for your browser.",
                DesktopState::Off => CONNECT_INFO,
            };
            setting_row(ui, "Spotify's home page", desc, |ui| self.connect_button(ui));
        });
        section(ui, "Your Spotify developer app", |ui| {
            let desc = "If you change it, you have to sign in again.";
            setting_row(ui, "Client ID", desc, |ui| {
                let id = self.settings_page.client_id.trim();
                let ok = config::valid_client_id(id) && id != self.settings.client_id;
                if btn(ui, "Save", Look::Soft, ok).clicked() {
                    self.be.send(Cmd::SaveClientId(id.to_owned()));
                }
                plain_field(ui, &mut self.settings_page.client_id, "Client ID", 284.0, false);
            });
            setting_row(ui, "Redirect URI", config::REDIRECT_URI, |ui| {
                if btn(ui, "Copy", Look::Soft, true).clicked() {
                    ui.ctx().copy_text(config::REDIRECT_URI.to_owned());
                    self.toast("Redirect URI copied");
                }
                if btn(ui, "Dashboard", Look::Soft, true).clicked() {
                    open_link(ui, config::DASHBOARD_URL);
                }
            });
        });
    }

    /// Connect, cancel or disconnect
    pub fn connect_button(&mut self, ui: &mut Ui) {
        let (label, look, cmd) = match self.desktop {
            DesktopState::Off => ("Connect", Look::Main, Cmd::DesktopLogin),
            DesktopState::Waiting => ("Cancel", Look::Soft, Cmd::DesktopCancel),
            DesktopState::On => ("Disconnect", Look::Soft, Cmd::DesktopLogout),
        };
        if btn(ui, label, look, true).clicked() {
            self.be.send(cmd);
        }
    }
}
