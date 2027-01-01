//! Sample data for `FEATHER_PREVIEW`, see docs/development.md.

mod home;
mod library;
mod lyrics;
mod pages;
mod sample;

use crate::{
    clock,
    model::Image,
    spotify::Device,
    ui::{appearance::Pick, prelude::*, settings::SettingsTab, sidebar::LibShow},
    update,
};
use sample::{Sample, picture};

/// `FEATHER_PREVIEW_<name>`
fn var(name: &str) -> Option<String> {
    std::env::var(format!("FEATHER_PREVIEW_{name}")).ok()
}

/// Pages start this far down.
pub fn scroll() -> Option<f32> {
    var("SCROLL")?.parse().ok()
}

/// For screenshots, unless `IDLE` is set
pub fn keeps_controls() -> bool {
    config::is_preview() && var("IDLE").is_none()
}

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
    pub fn preview(&mut self) {
        let s = Sample::new();
        self.phase = Phase::Ready;
        self.settings.private.set(var("PRIVATE").is_some(), clock::now_secs());
        self.me = Some(Me {
            id: "you".into(),
            display_name: "Preview".into(),
            product: "premium".into(),
            images: var("PICTURE").map(|file| Image { url: picture(&file), width: 640 }).into_iter().collect(),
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

    fn preview_player(&mut self, s: &Sample) {
        self.pb.track = s.tracks.get(2).cloned();
        self.pb.context = Some("playlist:p1".into());
        self.pb.position_ms = 61_000;
        self.pb.queue = s.tracks.iter().skip(14).take(2).cloned().collect();
        self.pb.upcoming = s.tracks.iter().skip(3).take(10).cloned().collect();
        // as after a single song
        if let Some(next) = var("NEXT") {
            self.pb.started_from = self.pb.track.as_ref().map(|t| t.name.clone());
            self.pb.similar = true;
            if next == "looking" {
                self.pb.upcoming.clear();
            }
        }
        self.engine = EngineInfo { state: EngineState::Ready, version: "2.0.0.24".into() };
        // "name|kind", like "Kitchen|speaker"
        if let Some(v) = var("REMOTE") {
            let (name, kind) = v.split_once('|').unwrap_or((&v, "smartphone"));
            self.pb.elsewhere = true;
            self.pb.playing = true;
            self.pb.remote = (!name.is_empty()).then(|| Device { name: name.into(), kind: kind.into() });
        }
        // every third song is liked
        for (i, t) in s.made_up.iter().chain(&s.tracks).enumerate() {
            self.likes.learn(t.id.clone(), i % 3 == 1, Instant::now());
        }
    }
}
