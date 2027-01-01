//! The full-screen player's top corners: where the music is from, and the buttons.

use super::Beside;
use crate::ui::{
    device::paint_device,
    keybinds::Action,
    prelude::*,
    window::{BUTTONS_W, window_buttons},
};

impl App {
    pub(super) fn stage_corners(&mut self, ui: &mut Ui, full: Rect, cover: Rect) {
        self.playing_from(ui, full, cover);
        let (mut x, mut cy) = (full.right() - 40.0, full.top() + 40.0);
        if !self.stage.fullscreen {
            cy = full.top() + TOP_LINE;
            window_buttons(ui, full.right() - 14.0, cy, tone().dim, Color32::from_white_alpha(36));
            x = full.right() - 14.0 - BUTTONS_W - 34.0;
        }
        if self.corner_button(ui, pos2(x, cy), ic::DOWN, false, "Close now playing (Esc)", "fs-close") {
            self.acts.push(Act::Stage(false));
        }
        let on = self.stage.fullscreen;
        let (glyph, tip) = if on { (ic::EXIT_FULLSCREEN, "Exit full screen") } else { (ic::FULLSCREEN, "Full screen") };
        let tip = self.keybinds.tip(tip, Action::Fullscreen);
        if self.corner_button(ui, pos2(x - 50.0, cy), glyph, false, &tip, "fs-full") {
            self.acts.push(Act::Fullscreen(!on));
        }
        let mut end = x - 80.0;
        if self.stage_has_room(full) {
            for (what, glyph, [show, hide], id) in [
                (Beside::Lyrics, ic::LYRICS, ["Show lyrics", "Hide lyrics"], "fs-lyrics"),
                (Beside::Queue, ic::QUEUE, ["Show what's next", "Hide what's next"], "fs-queue"),
            ] {
                let on = self.stage.beside == what;
                if self.corner_button(ui, pos2(end - 20.0, cy), glyph, on, if on { hide } else { show }, id) {
                    self.show_beside(what);
                }
                end -= 50.0;
            }
        }
        self.device_button(ui, pos2(end, cy));
    }

    /// Which list is playing, in the top left corner. In a small window the cover needs the room.
    fn playing_from(&self, ui: &Ui, full: Rect, cover: Rect) {
        let Some(key) = self.pb.context.as_ref().filter(|_| self.pb.track.is_some()) else { return };
        let title = self.context_title(key);
        let right = full.left() + 60.0 + text_width(ui, &title, semi(15.0)).max(100.0);
        let free = cover.top() > full.top() + 84.0 || cover.left() > right;
        if title.is_empty() || !free {
            return;
        }
        let mut label = LayoutJob::default();
        let (font_id, color) = (semi(11.0), Color32::from_white_alpha(150));
        let format = egui::TextFormat { font_id, color, extra_letter_spacing: 1.8, ..Default::default() };
        label.append("PLAYING FROM", 0.0, format);
        let p = ui.painter();
        p.galley(full.min + vec2(48.0, 40.0), p.layout_job(label), Color32::WHITE);
        p.text(full.min + vec2(48.0, 58.0), Align2::LEFT_TOP, title, semi(15.0), TEXT);
    }

    /// Returns whether it was clicked.
    fn corner_button(&mut self, ui: &mut Ui, c: Pos2, glyph: &str, on: bool, tip: &str, id: &str) -> bool {
        let resp = self.corner(ui, Rect::from_center_size(c, vec2(40.0, 40.0)), tip, id);
        let col = if on { tone().live } else { TEXT };
        ui.painter().text(c, Align2::CENTER_CENTER, glyph, icon(14.0), col);
        resp.clicked()
    }

    /// While another device has the music: which one, as a button that brings it here. It ends at
    /// `right`.
    fn device_button(&mut self, ui: &mut Ui, right: Pos2) {
        let Some(name) = self.other_device() else { return };
        let g = line_galley(ui, &name, semi(13.0), TEXT, 200.0);
        let r = Rect::from_min_max(pos2(right.x - g.size().x - 58.0, right.y - 20.0), right + vec2(0.0, 20.0));
        let tip = format!("Playing on {name}. Click to play on this {}.", computer!());
        let resp = self.corner(ui, r, &tip, "fs-device");
        let kind = self.pb.remote.as_ref().map_or("", |d| d.kind.as_str());
        paint_device(ui.painter(), pos2(r.left() + 26.0, right.y), 15.0, kind, tone().live);
        ui.painter().galley(pos2(r.left() + 42.0, right.y - g.size().y / 2.0), g, TEXT);
        if resp.clicked() {
            self.cmd(Cmd::PlayHere);
        }
    }

    /// The round shape these buttons have in common.
    fn corner(&mut self, ui: &mut Ui, r: Rect, tip: &str, id: &str) -> Response {
        let resp =
            ui.interact(r, Id::unique(id), Sense::click()).on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tip);
        ui.painter().rect_filled(r, 20, Color32::from_white_alpha(if resp.hovered() { 40 } else { 16 }));
        self.stage.rest.held |= resp.hovered();
        resp
    }
}
