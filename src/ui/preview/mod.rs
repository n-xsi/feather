//! What `FEATHER_PREVIEW` shows: any page, with made-up data, so layouts can be checked without an
//! account. The README lists what can be set.

mod home;
mod library;
mod lyrics;
mod pages;
mod sample;

use crate::{
    spotify::Device,
    ui::{appearance::Pick, prelude::*, settings::SettingsTab, sidebar::LibShow},
    update,
};
use sample::Sample;

/// What `FEATHER_PREVIEW_<name>` is set to.
fn var(name: &str) -> Option<String> {
    std::env::var(format!("FEATHER_PREVIEW_{name}")).ok()
}

/// How far down pages start, to check their lower parts.
pub fn scroll() -> Option<f32> {
    var("SCROLL")?.parse().ok()
}

/// The full-screen player's controls stay up so they show in screenshots, unless asked not to.
pub fn keeps_controls() -> bool {
    config::is_preview() && var("IDLE").is_none()
}

/// An open menu, to check its size.
pub fn menu(ctx: &egui::Context) {
    if var("MENU").is_none() {
        return;
    }
    let layer = egui::LayerId::new(egui::Order::Foreground, Id::unique("preview-menu-layer"));
    egui::Popup::new(Id::unique("preview-menu"), ctx.clone(), pos2(160.0, 430.0), layer)
        .open(true)
        .kind(egui::PopupKind::Menu)
        .show(|ui| {
            menu_item(ui, ic::PLAY, "Play");
            menu_item(ui, ic::SHUFFLE, "Shuffle play");
            menu_item(ui, ic::PIN, "Pin to top");
            menu_item(ui, ic::COPY, "Copy link");
        });
}

impl App {
    /// Fill the interface with made-up data, and open the page that's asked for.
    pub fn preview(&mut self) {
        let s = Sample::new();
        self.phase = Phase::Ready;
        self.me = Some(Me {
            id: "you".into(),
            display_name: "Preview".into(),
            product: "premium".into(),
            ..Default::default()
        });
        self.preview_library(&s);
        self.preview_local(&s);
        self.preview_options();
        self.preview_home(&s);
        self.preview_playlist(&s);
        self.preview_player(&s);
        self.preview_page(&s);
    }

    /// States of the interface to choose from.
    fn preview_options(&mut self) {
        if let Some(tab) = var("TAB") {
            self.settings_page.tab = match tab.as_str() {
                "playback" => SettingsTab::Playback,
                "customization" => SettingsTab::Customization,
                "shortcuts" => SettingsTab::Shortcuts,
                "updates" => SettingsTab::Updates,
                "storage" => SettingsTab::Storage,
                "about" => SettingsTab::About,
                _ => SettingsTab::Account,
            };
        }
        self.look.glass = var("GLASS").is_some();
        if let Some(theme) = var("THEME") {
            self.look.pick(Pick::Preset(theme));
        }
        let version = "0.2.0".to_owned();
        match var("UPDATE").as_deref() {
            Some("ready") => self.updates.updater.preview(update::State::Ready(version)),
            Some("downloading") => {
                let (done, total) = (4_200_000, 12_000_000);
                self.updates.updater.preview(update::State::Downloading { version, done, total });
            }
            _ => {}
        }
        match var("SIDE").as_deref() {
            Some("collapsed") => self.side.collapsed = true,
            Some("compact") => self.side.compact = true,
            Some("albums") => self.side.show = LibShow::Albums,
            _ => {}
        }
    }

    /// A song that's on, what comes after it, and which songs are liked.
    fn preview_player(&mut self, s: &Sample) {
        self.pb.track = s.tracks.get(2).cloned();
        self.pb.context = Some("playlist:p1".into());
        self.pb.position_ms = 61_000;
        self.pb.queue = s.tracks.iter().skip(14).take(2).cloned().collect();
        self.pb.upcoming = s.tracks.iter().skip(3).take(10).cloned().collect();
        self.engine = EngineInfo { state: EngineState::Ready, version: "2.0.0.24".into() };
        // Another device can have the music, as "name|kind" ("Kitchen|speaker").
        if let Some(v) = var("REMOTE") {
            let (name, kind) = v.split_once('|').unwrap_or((&v, "smartphone"));
            self.pb.elsewhere = true;
            self.pb.playing = true;
            self.pb.remote = (!name.is_empty()).then(|| Device { name: name.into(), kind: kind.into() });
        }
        // About every third song is liked.
        for (i, t) in s.made_up.iter().chain(&s.tracks).enumerate() {
            self.likes.learn(t.id.clone(), i % 3 == 1, Instant::now());
        }
    }
}
