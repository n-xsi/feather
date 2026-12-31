//! Settings, About.

use super::parts::{section, setting_row};
use crate::{
    ui::{
        open::{open_folder, open_link},
        prelude::*,
    },
    update::{REPO_URL, VERSION},
};

impl App {
    pub(super) fn about(&mut self, ui: &mut Ui) {
        section(ui, "", |ui| {
            let soloist = format!("Its sound comes from Spotify Soloist {}", self.engine.version);
            setting_row(ui, &format!("Feather {VERSION}"), soloist.trim_end(), |ui| {
                if btn(ui, "Source code", Look::Soft, true).clicked() {
                    open_link(ui, REPO_URL);
                }
            });
            setting_row(ui, "What's new", "What changed in this version, and the looks to pick from.", |ui| {
                if btn(ui, "Show", Look::Soft, true).clicked() {
                    self.welcome.open = true;
                }
            });
            setting_row(ui, "Found a problem?", "Report it on GitHub. The log helps a lot.", |ui| {
                if btn(ui, "Report", Look::Soft, true).clicked() {
                    open_link(ui, format!("{REPO_URL}/issues/new"));
                }
                if btn(ui, "Open log folder", Look::Soft, true).clicked() {
                    open_folder(&config::cache_root());
                }
            });
            setting_row(ui, "License", "MIT. Feather is not affiliated with or endorsed by Spotify.", |_| {});
        });
    }
}
