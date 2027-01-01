use crate::{clock, ui::prelude::*};

impl App {
    /// The round button at the top right. Shows the first letter if there's no picture.
    pub fn account(&mut self, ui: &mut Ui, c: Pos2, settings: bool) {
        let me = self.me.clone().unwrap_or_default();
        let r = Rect::from_center_size(c, vec2(34.0, 34.0));
        let resp = ui.interact(r, Id::unique("account"), Sense::click());
        let t = hover_t(ui, resp.id, resp.hovered());
        ui.painter().circle_filled(c, 17.0, lerp_color(tone().raised, tone().lifted, t));
        ui.painter().text(c, Align2::CENTER_CENTER, initial(me.name()), semi(14.0), TEXT);
        if let Some(u) = model::pick_image(&me.images, 64) {
            art_image(ui, r, &u, 17);
            ui.painter().circle_filled(c, 17.0, Color32::from_white_alpha((26.0 * t) as u8));
        }
        let private = self.settings.private.on();
        let shown = ui.ctx().animate_bool_with_time(resp.id.with("private"), private, 0.14);
        private_dot(ui.painter(), c + vec2(12.0, 12.0), shown);
        describe(&resp, me.name());
        egui::Popup::menu(&resp).align(egui::RectAlign::BOTTOM_END).gap(6.0).show(|ui| self.account_menu(ui, settings));
        let _ = resp.on_hover_cursor(CursorIcon::PointingHand);
    }

    /// With `settings` if there was no room for that button.
    fn account_menu(&mut self, ui: &mut Ui, settings: bool) {
        if menu_pick(ui, ic::PERSON, "Profile") {
            self.open(Route::Profile);
        }
        if settings && menu_pick(ui, ic::SETTINGS, "Settings") {
            self.open(Route::Settings);
        }
        let on = self.settings.private.on();
        if menu_pick(ui, if on { ic::CHECK } else { ic::LOCK }, "Private mode") {
            self.settings.private.set(!on, clock::now_secs());
            self.be.send(Cmd::ApplySettings(self.settings.clone()));
        }
        if menu_pick(ui, ic::SIGN_OUT, "Log out") {
            self.cmd(Cmd::Logout);
        }
    }
}
