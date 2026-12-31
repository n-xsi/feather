//! Settings, Account: signing out, and how Feather reaches Spotify.

use super::parts::{section, setting_row};
use crate::ui::{open::open_link, prelude::*};

/// What connecting gives and what it means, for Home and Settings.
pub const CONNECT_INFO: &str = "Connect Spotify's own home page to get its shelves and the playlists it makes \
    for you, plus artist banners and Spotify's lyrics. This signs in the way Spotify's desktop app does, in your \
    browser. Spotify doesn't support that for other apps: it can stop working, and Spotify could act against \
    accounts that use it.";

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
                DesktopState::On => "Connected: its shelves, playlists, banners and lyrics.",
                DesktopState::Waiting => "Finish signing in in your browser.",
                DesktopState::Off => CONNECT_INFO,
            };
            setting_row(ui, "Spotify's home page", desc, |ui| self.connect_button(ui));
        });
        section(ui, "Your Spotify developer app", |ui| {
            let desc = "Feather reaches Spotify through it. Changing it means signing in again.";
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

    /// Connect, cancel or disconnect the extra Spotify sign-in, whichever comes next.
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
