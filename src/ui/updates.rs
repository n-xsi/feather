//! Updates in the interface: the periodic check, the settings rows and the top-bar button.

use crate::config::UpdateMode;
use crate::ui::*;
use crate::update::{self, State};

/// How often a running Resona looks for a new version.
const CHECK_EVERY: Duration = Duration::from_secs(6 * 3600);

impl App {
    /// Check for a new version a few seconds after start, then every few hours.
    pub(crate) fn auto_update(&mut self, ctx: &egui::Context) {
        let mode = self.settings.updates;
        if mode == UpdateMode::Off {
            return;
        }
        let now = Instant::now();
        if now >= self.next_update_check {
            self.next_update_check = now + CHECK_EVERY;
            self.updater.check(mode == UpdateMode::Auto);
        }
        ctx.request_repaint_after(self.next_update_check.saturating_duration_since(now));
    }

    /// Start the new version and close this one.
    pub(crate) fn restart_to_update(&mut self, ctx: &egui::Context) {
        match update::restart() {
            Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(e) => self.toasts.push((format!("Couldn't restart Resona: {e}"), Instant::now())),
        }
    }

    /// A button in the page's top row once there's something to do about an update. It ends at
    /// `right`, and says all of it if there's `room`; returns where the row's next thing ends.
    pub(crate) fn update_badge(&mut self, ui: &mut Ui, right: Pos2, room: bool) -> f32 {
        let restart = if room { "Restart to update" } else { "Restart" };
        let (label, tip) = match self.updater.state() {
            State::Ready(_) => (restart, "A new version is installed. Restart Resona to use it."),
            State::Available(_) => ("Update", "A new version of Resona is out."),
            _ => return right.x,
        };
        let w = button_w(ui, Mark::None, label);
        let r = Rect::from_min_size(pos2(right.x - w, right.y - 18.0), vec2(w, 36.0));
        let resp = button(ui, r, Mark::None, label, Look::Soft, Id::unique("update-badge"));
        if resp.on_hover_text(tip).clicked() {
            if matches!(self.updater.state(), State::Ready(_)) {
                let ctx = ui.ctx().clone();
                self.restart_to_update(&ctx);
            } else {
                self.settings_tab = SettingsTab::Updates;
                self.acts.push(Act::Go(Route::Settings));
            }
        }
        r.left() - 6.0
    }

    /// The "Updates" rows on the settings page. Changes to the mode go into `s`.
    pub(crate) fn update_settings(&mut self, ui: &mut Ui, s: &mut config::Settings) {
        let state = self.updater.state();
        let desc = match &state {
            State::Disabled(why) => (*why).to_owned(),
            State::Idle => "New versions come from Resona's releases on GitHub.".into(),
            State::Checking => "Looking for a new version.".into(),
            State::UpToDate => "This is the latest version.".into(),
            State::Available(r) => format!("Version {} is available.", r.version),
            State::Downloading { version, done, total } => {
                let pct = if *total > 0 { (*done as f64 / *total as f64 * 100.0).round() as u32 } else { 0 };
                format!("Downloading {version}, {pct}%")
            }
            State::Ready(v) => format!("Version {v} is installed. Restart Resona to start using it."),
            State::Failed(e) => e.clone(),
        };
        setting_row(ui, &format!("Resona {}", update::VERSION), &desc, |ui| match &state {
            State::Disabled(_) => {}
            State::Ready(_) => {
                if btn(ui, "Restart now", Look::Main, true).clicked() {
                    let ctx = ui.ctx().clone();
                    self.restart_to_update(&ctx);
                }
            }
            State::Available(r) => {
                if btn(ui, &format!("Install {}", r.version), Look::Main, true).clicked() {
                    self.updater.install();
                }
                if btn(ui, "What's new", Look::Soft, true).clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(&r.url));
                }
            }
            _ => {
                if btn(ui, "Check now", Look::Soft, !state.busy()).clicked() {
                    self.updater.check(false);
                    self.next_update_check = Instant::now() + CHECK_EVERY;
                }
            }
        });
        if !matches!(state, State::Disabled(_)) {
            setting_row(ui, "New versions", "Resona looks when it starts, and every few hours.", |ui| {
                choice(ui, &mut s.updates, &UpdateMode::ALL.map(|m| (m, m.label())));
            });
        }
    }
}
