use crate::{
    config::UpdateMode,
    ui::{
        open::open_link,
        prelude::*,
        settings::{SettingsTab, setting_row},
    },
    update::{self, State, Updater},
};

const CHECK_EVERY: Duration = Duration::from_secs(6 * 3600);

pub struct Updates {
    pub updater: Updater,
    next_check: Instant,
}

impl Updates {
    pub fn new(ctx: egui::Context) -> Self {
        // not right at the start
        Updates { updater: Updater::new(ctx), next_check: Instant::now() + Duration::from_secs(8) }
    }
}

impl App {
    pub fn auto_update(&mut self, ctx: &egui::Context) {
        let mode = self.settings.updates;
        if mode == UpdateMode::Off {
            return;
        }
        let now = Instant::now();
        if now >= self.updates.next_check {
            self.updates.next_check = now + CHECK_EVERY;
            self.updates.updater.check(mode == UpdateMode::Auto);
        }
        ctx.request_repaint_after(self.updates.next_check.saturating_duration_since(now));
    }

    fn restart_to_update(&mut self, ctx: &egui::Context) {
        match update::restart() {
            Ok(()) => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            Err(e) => self.toast(format!("Couldn't restart Feather: {e}")),
        }
    }

    /// Only if there's something to do. `room` is for the longer text. Returns the left end.
    pub fn update_badge(&mut self, ui: &mut Ui, right: Pos2, room: bool) -> f32 {
        let restart = if room { "Restart to update" } else { "Restart" };
        let (label, tip) = match self.updates.updater.state() {
            State::Ready(_) => (restart, "A new version is installed. Restart Feather to use it."),
            State::Available(_) => ("Update", "A new version of Feather is out."),
            _ => return right.x,
        };
        let w = button_w(ui, Lead::Nothing, label);
        let r = Rect::from_min_size(pos2(right.x - w, right.y - 18.0), vec2(w, 36.0));
        let resp = button(ui, r, Lead::Nothing, label, Look::Soft, Id::unique("update-badge"));
        if resp.on_hover_text(tip).clicked() {
            if matches!(self.updates.updater.state(), State::Ready(_)) {
                let ctx = ui.ctx().clone();
                self.restart_to_update(&ctx);
            } else {
                self.settings_page.tab = SettingsTab::Updates;
                self.open(Route::Settings);
            }
        }
        r.left() - 6.0
    }

    pub fn update_settings(&mut self, ui: &mut Ui, s: &mut Settings) {
        let state = self.updates.updater.state();
        let desc = match &state {
            State::Disabled(why) => (*why).to_owned(),
            State::Idle => "New versions come from Feather's releases on GitHub.".into(),
            State::Checking => "Looking for a new version.".into(),
            State::UpToDate => "This is the latest version.".into(),
            State::Available(r) => format!("Version {} is available.", r.version),
            State::Downloading { version, done, total } => {
                let pct = if *total > 0 { (*done as f64 / *total as f64 * 100.0).round() as u32 } else { 0 };
                format!("Downloading {version}, {pct}%")
            }
            State::Ready(v) => format!("Version {v} is installed. Restart Feather to use it."),
            State::Failed(e) => e.clone(),
        };
        setting_row(ui, &format!("Feather {}", update::VERSION), &desc, |ui| match &state {
            State::Disabled(_) => {}
            State::Ready(_) => {
                if btn(ui, "Restart now", Look::Main, true).clicked() {
                    let ctx = ui.ctx().clone();
                    self.restart_to_update(&ctx);
                }
            }
            State::Available(r) => {
                if btn(ui, &format!("Install {}", r.version), Look::Main, true).clicked() {
                    self.updates.updater.install();
                }
                if btn(ui, "What's new", Look::Soft, true).clicked() {
                    open_link(ui, &r.url);
                }
            }
            _ => {
                if btn(ui, "Check now", Look::Soft, !state.busy()).clicked() {
                    self.updates.updater.check(false);
                    self.updates.next_check = Instant::now() + CHECK_EVERY;
                }
            }
        });
        if !matches!(state, State::Disabled(_)) {
            setting_row(ui, "New versions", "Feather looks for them when it starts and every few hours.", |ui| {
                choice(ui, &mut s.updates, &UpdateMode::ALL.map(|m| (m, m.label())));
            });
        }
    }
}
