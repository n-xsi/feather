mod about;
mod account;
mod custom;
mod parts;
mod playback;
mod shortcuts;
mod storage;
mod theme_card;
mod theme_editor;

pub use account::CONNECT_INFO;
pub use parts::setting_row;
pub use theme_card::{LABEL_H, music_card, new_card, theme_card};

use crate::ui::{keybinds::Action, prelude::*};
use parts::section;
use theme_editor::Pads;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SettingsTab {
    #[default]
    Account,
    Playback,
    Customization,
    Shortcuts,
    Updates,
    Storage,
    About,
}

const TABS: [(SettingsTab, &str); 7] = [
    (SettingsTab::Account, "Account"),
    (SettingsTab::Playback, "Playback"),
    (SettingsTab::Customization, "Customization"),
    (SettingsTab::Shortcuts, "Shortcuts"),
    (SettingsTab::Updates, "Updates"),
    (SettingsTab::Storage, "Storage"),
    (SettingsTab::About, "About"),
];

#[derive(Default)]
pub struct SettingsPage {
    pub tab: SettingsTab,
    pub recording: Option<Action>,
    pub client_id: String,
    pub key: String,
    pub cache_sizes: Option<CacheSizes>,
    /// Colour fields of the theme editor, made when needed
    pads: Option<Pads>,
    /// Scroll to the editor of the new theme
    made_theme: bool,
    /// `look` has changes that aren't saved yet
    unsaved: bool,
}

impl App {
    pub fn page_settings(&mut self, ui: &mut Ui) {
        page_title(ui, "Settings");
        let at = TABS.iter().position(|(t, _)| *t == self.settings_page.tab).unwrap_or(0);
        if let Some(i) = tabs(ui, &TABS.map(|(_, label)| label), at, "settings-tab") {
            self.settings_page.tab = TABS[i].0;
        }
        ui.add_space(18.0);
        ui.set_max_width(ui.available_width().min(820.0));
        if self.settings_page.tab != SettingsTab::Shortcuts {
            self.settings_page.recording = None;
        }

        // saved after the page is drawn
        let mut s = self.settings.clone();
        match self.settings_page.tab {
            SettingsTab::Account => self.account_settings(ui),
            SettingsTab::Playback => self.playback_settings(ui, &mut s),
            SettingsTab::Customization => self.customization(ui),
            SettingsTab::Shortcuts => self.shortcut_settings(ui),
            SettingsTab::Updates => section(ui, "", |ui| self.update_settings(ui, &mut s)),
            SettingsTab::Storage => self.storage_settings(ui, &mut s),
            SettingsTab::About => self.about(ui),
        }
        if s != self.settings {
            self.settings = s.clone();
            self.be.send(Cmd::ApplySettings(s));
        }
    }
}
