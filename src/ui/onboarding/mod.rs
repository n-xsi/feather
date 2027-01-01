//! Everything before the player: Client ID, sign-in, and what's new.

mod welcome;

pub use welcome::Welcome;

use crate::ui::{
    open::open_link,
    prelude::*,
    surface,
    surface::{Backdrop, paint_frame, panel_edge},
    window::{drag_zone, window_buttons},
};
use egui::emath::GuiRounding as _;

pub enum Phase {
    Starting,
    /// Needs a Client ID
    Setup(Setup),
    Login(Login),
    Ready,
}

#[derive(Default)]
pub struct Setup {
    pub input: String,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct Login {
    /// Waiting for the browser
    pub busy: bool,
    /// What to do there, if it isn't obvious
    pub step: String,
    pub error: Option<String>,
}

impl App {
    pub fn sign_in(&mut self, ui: &mut Ui) {
        let full = ui.max_rect();
        paint_frame(ui, full);
        drag_zone(ui, Rect::from_min_size(full.min, vec2(full.width(), 60.0)), "drag-frame");
        inside(ui, full.shrink2(vec2(12.0, 56.0)), |ui| match self.phase {
            Phase::Login(_) => self.login_screen(ui),
            Phase::Setup(_) => self.setup_screen(ui),
            // only for a moment, so just the logo
            _ => mark(ui.painter(), full.center(), 10.0),
        });
        window_buttons(ui, full.right() - 12.0, full.top() + TOP_LINE, tone().dim, tone().raised);
    }

    fn login_screen(&mut self, ui: &mut Ui) {
        let Phase::Login(login) = &self.phase else { return };
        let (mut go, mut to_setup) = (false, false);
        panel(ui, 420.0, "login", 0.0, |ui| {
            let (r, _) = ui.allocate_exact_size(vec2(46.0, 58.0), Sense::hover());
            mark(ui.painter(), r.center(), 9.0);
            ui.add_space(20.0);
            title_line(ui, "Sign in to Feather");
            note(ui, "Sign in with Spotify to load your library.");
            ui.add_space(26.0);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
            if login.busy {
                waiting(ui, r);
            } else {
                let id = Id::unique("login");
                go = button(ui, r, Lead::Nothing, "Continue with Spotify", Look::Main, id).clicked();
            }
            ui.add_space(16.0);
            match &login.error {
                Some(e) => warn(ui, &format!("Couldn't sign in: {e}")),
                None if login.busy && !login.step.is_empty() => note(ui, &login.step),
                None if login.busy => note(ui, "Finish in the browser tab that opened."),
                None => note(ui, "This opens your browser to approve the app."),
            }
            if !login.busy {
                ui.add_space(18.0);
                to_setup = link(ui, "Use another Client ID").clicked();
            }
        });
        if go {
            self.phase = Phase::Login(Login { busy: true, ..Default::default() });
            self.be.send(Cmd::Login);
        }
        if to_setup {
            self.phase = Phase::Setup(Setup { input: self.settings.client_id.clone(), error: None });
        }
    }

    fn setup_screen(&mut self, ui: &mut Ui) {
        let Phase::Setup(setup) = &mut self.phase else { return };
        let mut done = None;
        panel(ui, 620.0, "setup", 0.0, |ui| {
            title_line(ui, "Connect your Spotify developer app");
            note(
                ui,
                "Spotify lets an app like this have six users at most, so everyone has to make their own. It's free \
                 with Premium. You can only have one, so if you already made one, use that.",
            );
            ui.add_space(26.0);

            step(ui, 1, "Open the developer dashboard and log in with your Spotify account.");
            under(ui, |ui| {
                if btn(ui, "Open the dashboard", Look::Soft, true).clicked() {
                    open_link(ui, config::DASHBOARD_URL);
                }
            });
            step(ui, 2, "Click Create app. Any name works. Add this as the Redirect URI:");
            under(ui, redirect_uri);
            step(ui, 3, "Tick Web API, accept the terms and save.");
            step(ui, 4, "Open the app's settings and copy the Client ID here:");
            under(ui, |ui| done = client_id_field(ui, setup));
            if let Some(e) = &setup.error {
                under(ui, |ui| warn(ui, e));
            }
        });
        if let Some(id) = done {
            self.be.send(Cmd::SaveClientId(id));
            self.phase = Phase::Login(Login::default());
        }
    }
}

const PAD: Vec2 = vec2(40.0, 36.0);

/// Centred, as high as its content. `foot` is room at the bottom that stays when the rest scrolls.
fn panel(ui: &mut Ui, w: f32, id: &str, foot: f32, add: impl FnOnce(&mut Ui)) -> Rect {
    let room = ui.max_rect();
    let id = Id::unique(("panel", id));
    let known = ui.data(|d| d.get_temp::<f32>(id));
    let h = (known.unwrap_or(420.0) + foot + 2.0 * PAD.y).min(room.height());
    let r = Rect::from_center_size(room.center(), vec2(w.min(room.width()), h)).round_ui();
    surface::panel(ui, r);
    let mut part = r.shrink2(PAD);
    let w = part.width();
    // the scroll bar goes into the margin
    part.max += vec2(18.0, -foot);
    let out = inside(ui, part, |ui| {
        // the height is only known after the first frame
        if known.is_none() {
            ui.set_opacity(0.0);
            ui.ctx().request_repaint();
        }
        let mut out = egui::ScrollArea::vertical().id_salt(id).auto_shrink([false, false]).show(ui, |ui| {
            ui.set_max_width(w);
            add(ui);
            ui.min_rect().height()
        });
        // wider than the text, so all of it fades
        out.inner_rect = out.inner_rect.expand2(vec2(8.0, 0.0));
        fade_edges(ui, &out, 28.0, Backdrop::panel(ui.ctx()));
        out
    });
    panel_edge(ui, r);
    ui.data_mut(|d| d.insert_temp(id, out.inner));
    r
}

/// Instead of the button while the browser is open
fn waiting(ui: &Ui, r: Rect) {
    let (what, w) = ("Waiting for your browser", 28.0);
    ui.painter().rect_filled(r, R_CTRL, tone().raised);
    let x = r.center().x - (text_width(ui, what, semi(15.0)) + w) / 2.0;
    let t = ui.input(|i| i.time);
    spinner(ui.painter(), pos2(x + 8.0, r.center().y), 8.0, t, TEXT);
    ui.painter().text(pos2(x + w, r.center().y), Align2::LEFT_CENTER, what, semi(15.0), TEXT);
    ui.ctx().request_repaint();
}

fn redirect_uri(ui: &mut Ui) {
    let g = ui.painter().layout_no_wrap(config::REDIRECT_URI.to_owned(), FontId::monospace(13.5), TEXT);
    let (r, _) = ui.allocate_exact_size(vec2(g.size().x + 26.0, 36.0), Sense::hover());
    ui.painter().rect_filled(r, R_CTRL, tone().hover);
    ui.painter().galley(pos2(r.left() + 13.0, r.center().y - g.size().y / 2.0), g, TEXT);
    let id = Id::unique("copied-uri");
    let now = ui.input(|i| i.time);
    let copied = ui.data(|d| d.get_temp::<f64>(id)).is_some_and(|t| now - t < 2.0);
    if btn(ui, if copied { "Copied" } else { "Copy" }, Look::Soft, true).clicked() {
        ui.ctx().copy_text(config::REDIRECT_URI.to_owned());
        ui.data_mut(|d| d.insert_temp(id, now));
        ui.ctx().request_repaint_after(Duration::from_secs(2));
    }
}

/// Returns it once it's entered.
fn client_id_field(ui: &mut Ui, setup: &mut Setup) -> Option<String> {
    let w = (ui.available_width() - 110.0).clamp(160.0, 330.0);
    let field = plain_field(ui, &mut setup.input, "32 letters and digits", w, false);
    if field.changed() {
        setup.error = None;
    }
    let id = setup.input.trim();
    let ok = config::valid_client_id(id);
    let enter = field.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
    if !(btn(ui, "Continue", Look::Main, ok).clicked() || enter) {
        return None;
    }
    if !ok {
        setup.error = Some("That's not a Client ID. Those have 32 letters and digits.".into());
        return None;
    }
    Some(id.to_owned())
}

fn title_line(ui: &mut Ui, t: &str) {
    ui.add(egui::Label::new(egui::RichText::new(t).font(heavy(26.0))).wrap());
    ui.add_space(6.0);
}

fn note(ui: &mut Ui, t: &str) {
    ui.add(egui::Label::new(egui::RichText::new(t).font(body(14.5)).color(tone().dim)).wrap());
}

fn warn(ui: &mut Ui, t: &str) {
    ui.add(egui::Label::new(egui::RichText::new(t).font(body(14.5)).color(DANGER)).wrap());
}

/// Text starts here, after the number.
const STEP_X: f32 = 30.0;

fn step(ui: &mut Ui, n: usize, text: &str) {
    if n > 1 {
        ui.add_space(22.0);
    }
    ui.painter().text(ui.cursor().min, Align2::LEFT_TOP, n.to_string(), semi(15.0), tone().dim);
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(STEP_X);
        ui.vertical(|ui| ui.add(egui::Label::new(egui::RichText::new(text).font(body(15.0))).wrap()));
    });
}

fn under(ui: &mut Ui, add: impl FnOnce(&mut Ui)) {
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 8.0;
        ui.add_space(STEP_X);
        add(ui);
    });
}
