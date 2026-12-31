//! The page's top row: going back, search, settings and the account.

use crate::ui::{
    prelude::*,
    window::{BUTTONS_W, drag_zone},
};
use std::ops::RangeInclusive;

impl App {
    /// The row at the top of the page, between `x.start()` and `x.end()`. `solid` is how much it
    /// needs a background of its own, because the page has scrolled under it.
    pub fn top_row(&mut self, ui: &mut Ui, page: Rect, x: RangeInclusive<f32>, solid: f32) {
        let row = Rect::from_min_size(page.min, vec2(page.width(), TOP_H));
        if solid > 0.0 {
            let fill = tone().page.gamma_multiply(solid);
            let round = CornerRadius { nw: R_PAGE, ne: R_PAGE, sw: 0, se: 0 };
            ui.painter().rect_filled(row, round, fill);
            // What scrolls fades out below it.
            let from = pos2(row.left().max(self.page.still), row.bottom());
            let below = Rect::from_min_max(from, pos2(row.right() - 14.0, row.bottom() + 18.0));
            fade(ui.painter(), below, fill, false);
        }
        drag_zone(ui, row, "drag-page");

        // Without a column, the window's buttons are at the end of this row.
        let buttons = page.right() - 12.0 - BUTTONS_W - 8.0;
        let end = if self.has_column() { *x.end() } else { x.end().min(buttons) };
        let row = Rect::from_x_y_ranges(*x.start()..=end, row.y_range());
        let over = self.over_picture(solid);
        let right = self.top_right(ui, row, over);
        let left = self.top_left(ui, row, over);
        self.top_search(ui, pos2(left, row.center().y), (right - 12.0 - left).clamp(44.0, 340.0));
    }

    /// Whether the page's top row lies over a picture.
    pub fn over_picture(&self, solid: f32) -> bool {
        self.page.clear_top > 0.0 && solid < 0.5
    }

    /// The account, settings and updates, from the right end of `row`. Returns where they start.
    fn top_right(&mut self, ui: &mut Ui, row: Rect, over: bool) -> f32 {
        let (mut right, cy) = (row.right(), row.center().y);
        self.account(ui, pos2(right - 17.0, cy));
        right -= 34.0 + 8.0;
        if row.width() > 400.0 {
            let c = pos2(right - 18.0, cy);
            let on = over || self.nav.route == Route::Settings;
            if icon_btn(ui, c, 38.0, (ic::SETTINGS, 16.0), on, "Settings", Id::unique("top-settings")).clicked() {
                self.open(Route::Settings);
            }
            right -= 38.0 + 6.0;
        }
        // (In the narrowest windows, searching takes its room.)
        if row.width() > 280.0 || self.nav.route != Route::Search {
            right = self.update_badge(ui, pos2(right, cy), row.width() > 640.0);
        }
        right
    }

    /// Back and forward, from the left end of `row`. Returns where the next thing can start.
    fn top_left(&mut self, ui: &mut Ui, row: Rect, over: bool) -> f32 {
        let (mut left, cy) = (row.left(), row.center().y);
        if step_btn(ui, pos2(left + 13.0, cy), ic::BACK, !self.nav.back.is_empty(), over, "Go back") {
            self.acts.push(Act::Back);
        }
        left += 34.0;
        if row.width() > 340.0 {
            if step_btn(ui, pos2(left + 13.0, cy), ic::FORWARD, !self.nav.fwd.is_empty(), over, "Go forward") {
                self.acts.push(Act::Forward);
            }
            left += 34.0;
        }
        left + 8.0
    }

    /// The search field, `w` wide, starting at `left`. Typing in it opens the search page.
    fn top_search(&mut self, ui: &mut Ui, left: Pos2, w: f32) {
        let hint = match w {
            _ if w > 250.0 => "Search songs, artists, albums",
            _ if w > 88.0 => "Search",
            _ => "",
        };
        let focus = std::mem::take(&mut self.search.focus);
        let r = Rect::from_min_size(left - vec2(0.0, 20.0), vec2(w, 40.0));
        let field = inside(ui, r, |ui| search_field(ui, &mut self.search.text, "top-search", hint, w, 40.0, focus));
        if field.changed() {
            self.search.edited = Some(Instant::now());
        }
        let go = field.changed() || (field.gained_focus() && !self.search.text.trim().is_empty());
        if go && self.nav.route != Route::Search {
            self.open(Route::Search);
        }
    }

    /// The account's picture, or its first letter, which opens a menu.
    fn account(&mut self, ui: &mut Ui, c: Pos2) {
        let me = self.me.clone().unwrap_or_default();
        let name = if me.display_name.is_empty() { "Account" } else { &me.display_name };
        let r = Rect::from_center_size(c, vec2(34.0, 34.0));
        let resp = ui.interact(r, Id::unique("account"), Sense::click());
        let t = hover_t(ui, resp.id, resp.hovered());
        ui.painter().circle_filled(c, 17.0, lerp_color(tone().raised, tone().lifted, t));
        let initial = name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_default();
        ui.painter().text(c, Align2::CENTER_CENTER, initial, semi(14.0), TEXT);
        if let Some(u) = model::pick_image(&me.images, 64) {
            art_image(ui, r, &u, 17);
            ui.painter().circle_filled(c, 17.0, Color32::from_white_alpha((26.0 * t) as u8));
        }
        describe(&resp, name);
        egui::Popup::menu(&resp).align(egui::RectAlign::BOTTOM_END).show(|ui| self.account_menu(ui, name, &me.plan()));
        let _ = resp.on_hover_cursor(CursorIcon::PointingHand);
    }

    fn account_menu(&mut self, ui: &mut Ui, name: &str, plan: &str) {
        let w = menu_row_width(ui, text_width(ui, name, semi(14.0)).min(240.0) + 20.0).max(170.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, if plan.is_empty() { 34.0 } else { 50.0 }), Sense::hover());
        text_pair(ui, pos2(r.left() + 10.0, r.center().y - 1.0), w - 20.0, name, plan, false);
        if menu_pick(ui, ic::SETTINGS, "Settings") {
            self.open(Route::Settings);
        }
        if menu_pick(ui, ic::SIGN_OUT, "Log out") {
            self.cmd(Cmd::Logout);
        }
    }
}

/// Back or forward. `on` is whether there's somewhere to go, `over` whether it's over a picture.
fn step_btn(ui: &mut Ui, c: Pos2, glyph: &str, on: bool, over: bool, tip: &str) -> bool {
    if over {
        ui.painter().circle_filled(c, 16.0, Color32::from_black_alpha(if on { 120 } else { 60 }));
    }
    if !on {
        let col = if over { Color32::from_white_alpha(90) } else { tone().lifted };
        ui.painter().text(c, Align2::CENTER_CENTER, glyph, icon(14.0), col);
        return false;
    }
    icon_btn(ui, c, 32.0, (glyph, 14.0), over, tip, Id::unique(("step", glyph))).clicked()
}
