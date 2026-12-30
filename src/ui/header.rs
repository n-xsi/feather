//! The page's top row (going back, search, settings and the account), and what a window needs
//! without a system frame: something to drag it by, its buttons and its edges.

use crate::ui::*;
use std::ops::RangeInclusive;

/// Room the window's three buttons take.
const BUTTONS_W: f32 = 3.0 * 42.0;

impl App {
    /// The row at the top of the page, between `x.start()` and `x.end()`. `solid` is how much it
    /// needs a background of its own, because the page has scrolled under it.
    pub(crate) fn top_row(&mut self, ui: &mut Ui, page: Rect, x: RangeInclusive<f32>, solid: f32) {
        let row = Rect::from_min_size(page.min, vec2(page.width(), TOP_H));
        if solid > 0.0 {
            let fill = tone().page.gamma_multiply(solid);
            let round = CornerRadius { nw: R_PAGE, ne: R_PAGE, sw: 0, se: 0 };
            ui.painter().rect_filled(row, round, fill);
            // What scrolls fades out below it.
            let from = pos2(row.left().max(self.still), row.bottom());
            let below = Rect::from_min_max(from, pos2(row.right() - 14.0, row.bottom() + 18.0));
            fade(ui.painter(), below, fill, false, false);
        }
        drag_zone(ui, row, "drag-page");

        // From the right: the window's buttons if they're here, the account, settings.
        let cy = row.center().y;
        let over = self.over_picture(solid);
        let mut right = *x.end();
        if !self.has_column() {
            right = right.min(page.right() - 12.0 - BUTTONS_W - 8.0);
        }
        let room = right - x.start();
        self.account(ui, pos2(right - 17.0, cy));
        right -= 34.0 + 8.0;
        if room > 400.0 {
            let c = pos2(right - 18.0, cy);
            let on = over || self.route == Route::Settings;
            if icon_btn(ui, c, 38.0, ic::SETTINGS, 16.0, on, "Settings", Id::unique("top-settings")).clicked() {
                self.acts.push(Act::Go(Route::Settings));
            }
            right -= 38.0 + 6.0;
        }
        // (In the narrowest windows, searching takes its room.)
        if room > 280.0 || self.route != Route::Search {
            right = self.update_badge(ui, pos2(right, cy), room > 640.0);
        }

        // From the left: back and forward, then search.
        let mut left = *x.start();
        let (back, fwd) = (!self.back.is_empty(), !self.fwd.is_empty());
        if step_btn(ui, pos2(left + 13.0, cy), ic::BACK, back, over, "Go back") {
            self.acts.push(Act::Back);
        }
        left += 34.0;
        if room > 340.0 {
            if step_btn(ui, pos2(left + 13.0, cy), ic::FORWARD, fwd, over, "Go forward") {
                self.acts.push(Act::Forward);
            }
            left += 34.0;
        }
        left += 8.0;
        let w = (right - 12.0 - left).clamp(44.0, 340.0);
        let field = Rect::from_min_size(pos2(left, cy - 20.0), vec2(w, 40.0));
        ui.scope_builder(egui::UiBuilder::new().max_rect(field), |ui| {
            let focus = std::mem::take(&mut self.search_focus);
            let hint = match w {
                _ if w > 250.0 => "Search songs, artists, albums",
                _ if w > 88.0 => "Search",
                _ => "",
            };
            let r = search_field(ui, &mut self.search_q, "top-search", hint, w, 40.0, focus);
            let go = r.changed() || (r.gained_focus() && !self.search_q.trim().is_empty());
            if r.changed() {
                self.search_edit = Some(Instant::now());
            }
            if go && self.route != Route::Search {
                self.acts.push(Act::Go(Route::Search));
            }
        });
    }

    /// Whether the page's top row lies over a picture.
    pub(crate) fn over_picture(&self, solid: f32) -> bool {
        self.clear_top > 0.0 && solid < 0.5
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
        egui::Popup::menu(&resp).align(egui::RectAlign::BOTTOM_END).show(|ui| {
            let plan =
                if me.product.is_empty() { String::new() } else { format!("Spotify {}", capitalize(&me.product)) };
            let w = menu_row_width(ui, text_width(ui, name, semi(14.0)).min(240.0) + 20.0).max(170.0);
            let (r, _) = ui.allocate_exact_size(vec2(w, if plan.is_empty() { 34.0 } else { 50.0 }), Sense::hover());
            text_pair(ui, pos2(r.left() + 10.0, r.center().y - 1.0), w - 20.0, name, &plan, false);
            if menu_item(ui, ic::SETTINGS, "Settings").clicked() {
                self.acts.push(Act::Go(Route::Settings));
                ui.close();
            }
            if menu_item(ui, ic::SIGN_OUT, "Log out").clicked() {
                self.be.send(Cmd::Logout);
                ui.close();
            }
        });
        let _ = resp.on_hover_cursor(CursorIcon::PointingHand);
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
    icon_btn(ui, c, 32.0, glyph, 14.0, over, tip, Id::unique(("step", glyph))).clicked()
}

/// The frame's colour at `p`: from one corner of the window to the other.
pub(crate) fn frame_at(full: Rect, p: Pos2) -> Color32 {
    let t = (p.x - full.left()) / full.width().max(1.0) + (p.y - full.top()) / full.height().max(1.0);
    lerp_color(tone().frame[0], tone().frame[1], (t / 2.0).clamp(0.0, 1.0))
}

/// What everything lies on.
pub(crate) fn paint_frame(p: &Painter, full: Rect) {
    let mut m = egui::Mesh::default();
    for c in [full.left_top(), full.right_top(), full.left_bottom(), full.right_bottom()] {
        m.colored_vertex(c, frame_at(full, c));
    }
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 3, 2);
    p.add(m);
}

/// Moves the window when dragged, and maximizes it when double-clicked. Whatever is drawn after
/// it takes its own clicks.
pub(crate) fn drag_zone(ui: &mut Ui, r: Rect, id: &str) {
    let ctx = ui.ctx().clone();
    let drag = ui.interact(r, Id::unique(id), Sense::click_and_drag());
    if drag.double_clicked() {
        let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
    } else if drag.drag_started_by(egui::PointerButton::Primary) {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}

/// Resize from the window edges and corners (lost along with the system frame).
pub(crate) fn resize_edges(ctx: &egui::Context) {
    use egui::{ResizeDirection as D, ViewportCommand};
    if ctx.input(|i| i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false)) {
        return;
    }
    let Some(pos) = ctx.input(|i| i.pointer.latest_pos()) else { return };
    let r = ctx.content_rect();
    let m = 6.0;
    let (l, rt, t, b) = (pos.x - r.left() < m, r.right() - pos.x < m, pos.y - r.top() < m, r.bottom() - pos.y < m);
    let dir = match (l, rt, t, b) {
        (true, _, true, _) => Some(D::NorthWest),
        (_, true, true, _) => Some(D::NorthEast),
        (true, _, _, true) => Some(D::SouthWest),
        (_, true, _, true) => Some(D::SouthEast),
        (true, ..) => Some(D::West),
        (_, true, ..) => Some(D::East),
        (_, _, true, _) => Some(D::North),
        (_, _, _, true) => Some(D::South),
        _ => None,
    };
    let Some(dir) = dir else { return };
    ctx.set_cursor_icon(match dir {
        D::North | D::South => CursorIcon::ResizeVertical,
        D::East | D::West => CursorIcon::ResizeHorizontal,
        D::NorthWest | D::SouthEast => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    });
    if ctx.input(|i| i.pointer.primary_pressed()) {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}

/// Minimize / maximize / close, ending at `right`, centred on `cy`.
/// They're `rest` until pointed at, and then on a field of colour `hover`.
pub(crate) fn window_buttons(ui: &mut Ui, right: f32, cy: f32, rest: Color32, hover: Color32) {
    let ctx = ui.ctx().clone();
    let round = if tone().stage { 8 } else { R_CTRL };
    let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
    let buttons = [
        (ic::WIN_MIN, "Minimize", 0u8),
        (if maximized { ic::WIN_RESTORE } else { ic::WIN_MAX }, if maximized { "Restore" } else { "Maximize" }, 1),
        (ic::WIN_CLOSE, "Close", 2),
    ];
    for (i, (glyph, tip, kind)) in buttons.iter().enumerate() {
        let x = right - 42.0 * (3 - i) as f32;
        let r = Rect::from_min_size(pos2(x, cy - 20.0), vec2(40.0, 40.0));
        let resp = ui.interact(r, Id::unique(("winbtn", i)), Sense::click()).on_hover_text(*tip);
        describe(&resp, tip);
        let close = *kind == 2;
        if resp.hovered() {
            ui.painter().rect_filled(r, round, if close { Color32::from_rgb(0xC4, 0x2B, 0x1C) } else { hover });
        }
        let col = if resp.hovered() { if close { Color32::WHITE } else { TEXT } } else { rest };
        ui.painter().text(r.center(), Align2::CENTER_CENTER, *glyph, icon(10.0), col);
        if resp.clicked() {
            ctx.send_viewport_cmd(match kind {
                0 => egui::ViewportCommand::Minimized(true),
                1 => egui::ViewportCommand::Maximized(!maximized),
                _ => egui::ViewportCommand::Close,
            });
        }
    }
}
