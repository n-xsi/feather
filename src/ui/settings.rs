//! The settings page: tabs of grouped settings, including the shortcut editor, and the
//! player status texts shown elsewhere.

use crate::ui::*;

/// The settings page's tabs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum SettingsTab {
    #[default]
    Account,
    Playback,
    Shortcuts,
    Updates,
    Storage,
    About,
}

impl SettingsTab {
    const ALL: [SettingsTab; 6] = [
        SettingsTab::Account,
        SettingsTab::Playback,
        SettingsTab::Shortcuts,
        SettingsTab::Updates,
        SettingsTab::Storage,
        SettingsTab::About,
    ];

    fn label(self) -> &'static str {
        match self {
            SettingsTab::Account => "Account",
            SettingsTab::Playback => "Playback",
            SettingsTab::Shortcuts => "Shortcuts",
            SettingsTab::Updates => "Updates",
            SettingsTab::Storage => "Storage",
            SettingsTab::About => "About",
        }
    }
}

const REPO_URL: &str = "https://github.com/n-xsi/resona";

impl App {
    pub(crate) fn page_settings(&mut self, ui: &mut Ui) {
        page_title(ui, "Settings");
        let at = SettingsTab::ALL.iter().position(|t| *t == self.settings_tab).unwrap_or(0);
        if let Some(i) = tabs(ui, &SettingsTab::ALL.map(|t| t.label()), at, "settings-tab") {
            self.settings_tab = SettingsTab::ALL[i];
        }
        ui.add_space(18.0);
        ui.set_max_width(ui.available_width().min(820.0));
        if self.settings_tab != SettingsTab::Shortcuts {
            self.recording = None;
        }

        let mut s = self.settings.clone();
        match self.settings_tab {
            SettingsTab::Account => self.account_settings(ui),
            SettingsTab::Playback => self.playback_settings(ui, &mut s),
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

    fn account_settings(&mut self, ui: &mut Ui) {
        let me = self.me.clone().unwrap_or_default();
        section(ui, "", |ui| {
            let plan =
                if me.product.is_empty() { String::new() } else { format!("Spotify {}", capitalize(&me.product)) };
            let name = if me.display_name.is_empty() { "Signed in".to_owned() } else { me.display_name.clone() };
            setting_row(ui, &name, &plan, |ui| {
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
            let desc = "Resona reaches Spotify through it. Changing it means signing in again.";
            setting_row(ui, "Client ID", desc, |ui| {
                let id = self.client_id_input.trim();
                let ok = config::valid_client_id(id) && id != self.settings.client_id;
                if btn(ui, "Save", Look::Soft, ok).clicked() {
                    self.be.send(Cmd::SaveClientId(self.client_id_input.trim().to_owned()));
                }
                plain_field(ui, &mut self.client_id_input, "Client ID", 284.0, false);
            });
            setting_row(ui, "Redirect URI", REDIRECT_URI, |ui| {
                if btn(ui, "Copy", Look::Soft, true).clicked() {
                    ui.ctx().copy_text(REDIRECT_URI.to_owned());
                    self.toasts.push(("Redirect URI copied".into(), Instant::now()));
                }
                if btn(ui, "Dashboard", Look::Soft, true).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(config::DASHBOARD_URL));
                }
            });
        });
    }

    fn playback_settings(&mut self, ui: &mut Ui, s: &mut config::Settings) {
        section(ui, "", |ui| self.player_settings(ui));
        section(ui, "Listening", |ui| {
            let desc = "After a song you play on its own, from Home or Search, keep playing similar ones.";
            setting_row(ui, "Radio", desc, |ui| {
                toggle(ui, &mut s.radio, "Radio");
            });
            let desc = "Spotify decides how well it streams: with Premium, lossless up to 24-bit/44.1 kHz. \
                        Your own FLAC, ALAC and WAV files always play in full quality.";
            setting_row(ui, "Audio quality", desc, |_| {});
        });
    }

    fn storage_settings(&mut self, ui: &mut Ui, s: &mut config::Settings) {
        let sizes = self.cache_sizes.map_or_else(
            || "Measuring".to_owned(),
            |c| {
                let (audio, images, data) = (fmt_bytes(c.audio), fmt_bytes(c.images), fmt_bytes(c.data));
                format!("{audio} of songs, {images} of covers and {data} of library data")
            },
        );
        section(ui, "", |ui| {
            setting_row(ui, "Kept on this PC", &sizes, |ui| {
                if btn(ui, "Clear", Look::Soft, true).clicked() {
                    self.be.send(Cmd::ClearCache);
                }
            });
            let desc = "Songs you've played start at once the next time, and use no data.";
            setting_row(ui, "Most space for songs", desc, |ui| {
                choice(
                    ui,
                    &mut s.audio_cache_gb,
                    &[(1, "1 GB"), (2, "2 GB"), (5, "5 GB"), (10, "10 GB"), (20, "20 GB")],
                );
            });
        });
    }

    fn about(&mut self, ui: &mut Ui) {
        section(ui, "", |ui| {
            let soloist = format!("Its sound comes from Spotify Soloist {}", self.engine.version);
            setting_row(ui, &format!("Resona {}", crate::update::VERSION), soloist.trim_end(), |ui| {
                if btn(ui, "Source code", Look::Soft, true).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(REPO_URL));
                }
            });
            setting_row(ui, "Found a problem?", "Report it on GitHub. The log helps a lot.", |ui| {
                if btn(ui, "Report", Look::Soft, true).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(format!("{REPO_URL}/issues/new")));
                }
                if btn(ui, "Open log folder", Look::Soft, true).clicked() {
                    open_folder(&config::cache_root());
                }
            });
            setting_row(ui, "License", "MIT. Resona is not affiliated with or endorsed by Spotify.", |_| {});
        });
    }

    /// Shortcut editor: click a key to record a new one.
    fn shortcut_settings(&mut self, ui: &mut Ui) {
        self.record_shortcut(ui);
        ui.horizontal(|ui| {
            ui.set_min_height(36.0);
            let how = "Click a shortcut, then press the new keys. Backspace removes it.";
            ui.label(egui::RichText::new(how).font(body(14.0)).color(tone().dim));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !self.keybinds.all_default() && btn(ui, "Reset all", Look::Soft, true).clicked() {
                    self.keybinds = Keybinds::default();
                    self.keybinds.save();
                    self.recording = None;
                }
            });
        });
        ui.add_space(18.0);
        for group in ["Playback", "Volume", "Navigation"] {
            section(ui, group, |ui| {
                for a in Action::ALL.into_iter().filter(|a| a.group() == group) {
                    setting_row(ui, a.label(), "", |ui| self.shortcut_control(ui, a));
                }
            });
        }
        section(ui, "Always on", |ui| {
            for (k, d) in [
                ("Esc", "Leave the full-screen player"),
                ("Mouse side buttons", "Go back and forward"),
                ("Double-click", "Play a song"),
                ("Right-click", "Everything else you can do with it"),
            ] {
                setting_row(ui, d, "", |ui| {
                    ui.label(egui::RichText::new(k).font(semi(13.5)).color(tone().dim));
                });
            }
        });
    }

    fn shortcut_control(&mut self, ui: &mut Ui, a: Action) {
        let recording = self.recording == Some(a);
        let text = match (recording, self.keybinds.get(a)) {
            (true, _) => "Press the keys".to_owned(),
            (false, Some(b)) => b.text(),
            (false, None) => "Not set".to_owned(),
        };
        let unset = !recording && self.keybinds.get(a).is_none();
        if key_chip(ui, &text, recording, unset, Id::unique(("key", a.label()))).clicked() {
            self.recording = if recording { None } else { Some(a) };
        }
        if !self.keybinds.is_default(a) {
            ui.add_space(6.0);
            if link(ui, "Reset").clicked() {
                if let Some(other) = self.keybinds.reset(a) {
                    self.toasts.push((format!("Removed from \"{}\"", other.label()), Instant::now()));
                }
                self.keybinds.save();
            }
        }
    }

    /// While recording, the next key press (with its modifiers) becomes the shortcut.
    fn record_shortcut(&mut self, ui: &mut Ui) {
        let Some(a) = self.recording else { return };
        let pressed = ui.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. } => Some((*key, *modifiers)),
                _ => None,
            })
        });
        let Some((key, mods)) = pressed else { return };
        // Keep the key from also acting on the page (Space pressing a button, Esc, ...).
        ui.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_))));
        self.recording = None;
        let none = !mods.ctrl && !mods.alt && !mods.shift && !mods.command;
        match key {
            Key::Escape if none => return,
            Key::Backspace | Key::Delete if none => {
                self.keybinds.set(a, None);
            }
            _ => {
                if let Some(other) = self.keybinds.set(a, Some(Binding::from_event(key, mods))) {
                    self.toasts.push((
                        format!(
                            "{} was used for \"{}\"; it's now \"{}\"",
                            Binding::from_event(key, mods).text(),
                            other.label(),
                            a.label()
                        ),
                        Instant::now(),
                    ));
                }
            }
        }
        self.keybinds.save();
    }

    fn player_settings(&mut self, ui: &mut Ui) {
        setting_row(ui, "Player", engine_status(&self.engine.state), |ui| match &self.engine.state {
            EngineState::Failed(_) => {
                if btn(ui, "Try again", Look::Main, true).clicked() {
                    self.be.send(Cmd::RestartEngine);
                }
            }
            EngineState::Ready | EngineState::Unpaired => {
                if btn(ui, "Restart", Look::Soft, true).clicked() {
                    self.be.send(Cmd::RestartEngine);
                }
            }
            _ => {}
        });
        let has_key = self.settings.soloist_key;
        let desc = if has_key {
            "Saved. Spotify's player keeps it on this PC; Resona never stores or sends it anywhere."
        } else {
            "Spotify's player needs one from your developer account, which takes Premium."
        };
        setting_row(ui, "Soloist key", desc, |ui| {
            let ok = self.key_input.trim().len() >= 16;
            if btn(ui, "Save", if ok { Look::Main } else { Look::Soft }, ok).clicked() {
                self.be.send(Cmd::SaveSoloistKey(self.key_input.trim().to_owned()));
                self.key_input.clear();
            }
            let hint = if has_key { "Another key" } else { "Paste it here" };
            plain_field(ui, &mut self.key_input, hint, 180.0, true);
            if btn(ui, "Get a key", Look::Soft, true).clicked() {
                ui.ctx().open_url(egui::OpenUrl::new_tab(config::SOLOIST_KEY_URL));
            }
        });
        let can = has_key && !matches!(self.engine.state, EngineState::Downloading | EngineState::Starting);
        let desc = "Once: open Spotify on your phone or PC, tap the devices icon and pick \"Resona\". \
                    Pair again to switch accounts.";
        setting_row(ui, "Your account", desc, |ui| {
            if btn(ui, "Pair again", Look::Soft, can).clicked() {
                self.be.send(Cmd::Repair);
            }
        });
        let desc = "Spotify's player expires every 90 days. Resona gets a fresh one from Spotify by itself.";
        setting_row(ui, "Player updates", desc, |ui| {
            if btn(ui, "Update now", Look::Soft, can).clicked() {
                self.be.send(Cmd::UpdateEngine);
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
        EngineState::Unpaired => "Waiting for you to pick \"Resona\" in a Spotify app",
        EngineState::Ready => "Ready",
        EngineState::Failed(e) => e,
    }
}

impl App {
    /// The other device that has the music, playing or paused: what it's called, if known. Only
    /// while there is something to move over to this PC.
    pub(crate) fn other_device(&self) -> Option<String> {
        let t = self.pb.track.as_ref().filter(|_| self.pb.elsewhere)?;
        if crate::local::is_local(&t.uri) || (self.pb.remote.is_none() && !self.pb.playing) {
            return None;
        }
        Some(self.pb.remote.as_ref().map_or_else(|| "Another device".to_owned(), |d| d.name.clone()))
    }
}

/// A device of `kind` (Spotify's word for it) as a small picture centred on `c`, `size` tall.
/// Phones and tablets are drawn: the icon fonts have no glyph for them on every system.
pub(crate) fn paint_device(p: &Painter, c: Pos2, size: f32, kind: &str, col: Color32) {
    match kind {
        "smartphone" | "tablet" => {
            let w = size * if kind == "tablet" { 0.78 } else { 0.56 };
            let r = Rect::from_center_size(c, vec2(w, size * 0.96));
            p.rect_stroke(r, size * 0.14, Stroke::new(size * 0.095, col), egui::StrokeKind::Inside);
            p.circle_filled(pos2(c.x, r.bottom() - size * 0.17), size * 0.06, col);
        }
        "computer" | "tv" | "game_console" | "cast_video" | "stb" => {
            p.text(c, Align2::CENTER_CENTER, ic::PC, icon(size), col);
        }
        _ => {
            p.text(c, Align2::CENTER_CENTER, ic::VOL3, icon(size), col);
        }
    }
}

pub(crate) fn idle_message(s: &EngineState) -> &'static str {
    match s {
        EngineState::NeedKey => "Add your Soloist key in Settings to play music.",
        EngineState::Unpaired => "Open Spotify on your phone or PC, tap the devices icon and pick \"Resona\".",
        EngineState::Downloading | EngineState::Starting => "The player is starting.",
        EngineState::Failed(_) => "The player stopped. Check Settings.",
        _ => "Pick a song to start listening.",
    }
}

/// Settings that belong together, with an optional heading.
fn section(ui: &mut Ui, title: &str, rows: impl FnOnce(&mut Ui)) {
    if !title.is_empty() {
        ui.label(egui::RichText::new(title).font(heavy(17.0)));
        ui.add_space(4.0);
    }
    ui.vertical(|ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        ui.set_width(ui.available_width());
        rows(ui);
    });
    ui.add_space(34.0);
}

/// One setting: a title and description on the left, its control on the right. Rows after the
/// first in a section get a dividing line.
pub(crate) fn setting_row(ui: &mut Ui, title: &str, desc: &str, control: impl FnOnce(&mut Ui)) {
    let w = ui.available_width();
    if ui.cursor().top() > ui.min_rect().top() + 1.0 {
        let left = ui.min_rect().left();
        ui.painter().hline(left..=left + w, ui.cursor().top(), Stroke::new(1.0, tone().line));
    }
    // The text gets what the controls leave (as wide as they were last frame).
    let ctl_id = Id::unique(("setting-controls", title));
    let ctl_w: f32 = ui.data(|d| d.get_temp(ctl_id)).unwrap_or(w * 0.4);
    // Controls that would squeeze it go below it instead.
    let below = w - ctl_w - 32.0 < 220.0 && ctl_w > 0.0;
    let text_w = if below { w } else { (w - ctl_w - 32.0).min(520.0) };
    let text = |ui: &mut Ui| {
        ui.vertical(|ui| {
            ui.set_max_width(text_w);
            ui.add_space(if desc.is_empty() { 18.0 } else { 14.0 });
            ui.label(wrap_galley(ui, title, semi(14.5), TEXT, text_w, 2));
            if !desc.is_empty() {
                ui.add_space(1.0);
                ui.label(wrap_galley(ui, desc, body(13.5), tone().dim, text_w, 8));
            }
            ui.add_space(if desc.is_empty() { 18.0 } else { 15.0 });
        });
    };
    let controls = |ui: &mut Ui, layout: egui::Layout| {
        let room = ui.available_width();
        ui.with_layout(layout, |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            control(ui);
            let used = room - ui.available_width();
            ui.data_mut(|d| d.insert_temp(ctl_id, used));
        });
    };
    if below {
        text(ui);
        ui.allocate_ui(vec2(w, 36.0), |ui| controls(ui, egui::Layout::right_to_left(egui::Align::Center)));
        ui.add_space(14.0);
    } else {
        ui.horizontal(|ui| {
            ui.set_min_height(56.0);
            text(ui);
            controls(ui, egui::Layout::right_to_left(egui::Align::Center));
        });
    }
}

/// A keyboard shortcut to click; `active` while it waits for new keys.
fn key_chip(ui: &mut Ui, text: &str, active: bool, unset: bool, id: Id) -> Response {
    let size = vec2((text_width(ui, text, semi(13.5)) + 26.0).max(64.0), 34.0);
    let (r, _) = ui.allocate_exact_size(size, Sense::hover());
    let resp = ui.interact(r, id, Sense::click());
    let t = hover_t(ui, id, resp.hovered());
    let (fill, ink) = if active {
        (TEXT, INK)
    } else {
        (lerp_color(tone().raised, tone().lifted, t), if unset { tone().dim } else { TEXT })
    };
    ui.painter().rect_filled(r, R_CTRL, fill);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, text, semi(13.5), ink);
    describe(&resp, text);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// An on/off switch.
fn toggle(ui: &mut Ui, on: &mut bool, label: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(44.0, 26.0), Sense::hover());
    let id = Id::unique(("toggle", label));
    let resp = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if resp.clicked() {
        *on = !*on;
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Switch, true, *on, label));
    let t = smooth(ui.ctx().animate_bool_with_time(id.with("on"), *on, 0.14));
    let off = lerp_color(tone().raised, tone().lifted, 0.5 + 0.5 * hover_t(ui, id, resp.hovered()));
    ui.painter().rect_filled(r, 13, lerp_color(off, TEXT, t));
    let x = egui::lerp(r.left() + 13.0..=r.right() - 13.0, t);
    ui.painter().circle_filled(pos2(x, r.center().y), 9.0, lerp_color(tone().dim, INK, t));
}

pub(crate) fn fmt_bytes(b: u64) -> String {
    let mb = b as f64 / (1024.0 * 1024.0);
    if mb >= 1024.0 {
        format!("{:.1} GB", mb / 1024.0)
    } else if mb >= 1.0 {
        format!("{mb:.0} MB")
    } else {
        format!("{} KB", b / 1024)
    }
}
