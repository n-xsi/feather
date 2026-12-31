//! Previous, play and next, shuffle and repeat.

use crate::ui::prelude::*;

impl App {
    /// Previous, play and next around `c`; with room, shuffle and repeat too.
    pub(super) fn transport(&mut self, ui: &mut Ui, c: Pos2, all: bool) {
        let on = self.pb.track.is_some();
        ui.scope(|ui| {
            if !on {
                ui.disable();
            }
            let step = vec2(if all { 52.0 } else { 46.0 }, 0.0);
            if icon_btn(ui, c - step, 38.0, (ic::PREV, 16.0), on, "Previous", Id::unique("bar-prev")).clicked() {
                self.cmd(Cmd::Prev);
            }
            if icon_btn(ui, c + step, 38.0, (ic::NEXT, 16.0), on, "Next", Id::unique("bar-next")).clicked() {
                self.cmd(Cmd::Next);
            }
            self.play_ring(ui, c);
        });
        if all {
            self.shuffle_button(ui, c - vec2(102.0, 0.0), false, Id::unique("bar-shuffle"));
            self.repeat_button(ui, c + vec2(102.0, 0.0));
        }
    }

    /// Play or pause: a ring that fills under the pointer.
    fn play_ring(&mut self, ui: &mut Ui, c: Pos2) {
        const R: f32 = 21.0;
        let id = Id::unique("bar-play");
        let resp = ui.interact(Rect::from_center_size(c, Vec2::splat(R * 2.0)), id, Sense::click());
        let t = hover_t(ui, id, resp.hovered());
        if t > 0.0 {
            ui.painter().circle_filled(c, R, TEXT.gamma_multiply(t));
        }
        ui.painter().circle_stroke(c, R - 0.8, Stroke::new(1.6, TEXT));
        let ink = lerp_color(TEXT, INK, t);
        if self.pb.loading && self.pb.playing {
            spinner(ui.painter(), c, 8.0, ui.input(|i| i.time), ink);
            ui.ctx().request_repaint_after(Duration::from_millis(30));
        } else {
            play_glyph(ui.painter(), c, 12.0, self.pb.playing, ink);
        }
        let tip = if self.pb.playing { "Pause" } else { "Play" };
        describe(&resp, tip);
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            self.cmd(Cmd::TogglePause);
        }
    }

    /// Switches shuffle on and off. (Pages have a bigger one.)
    pub fn shuffle_button(&mut self, ui: &mut Ui, c: Pos2, big: bool, id: Id) {
        let on = self.pb.shuffle;
        let tip = if on { "Turn shuffle off" } else { "Turn shuffle on" };
        if mode_btn(ui, c, big, ic::SHUFFLE, on, tip, id) {
            self.cmd(Cmd::Shuffle(!on));
        }
    }

    fn repeat_button(&mut self, ui: &mut Ui, c: Pos2) {
        let (glyph, tip) = match self.pb.repeat {
            Repeat::Off => (ic::REPEAT_ALL, "Repeat all"),
            Repeat::All => (ic::REPEAT_ALL, "Repeat this song"),
            Repeat::One => (ic::REPEAT_ONE, "Turn repeat off"),
        };
        let on = self.pb.repeat != Repeat::Off;
        if mode_btn(ui, c, false, glyph, on, tip, Id::unique("bar-repeat")) {
            self.cmd(Cmd::Repeat(self.pb.repeat.next()));
        }
    }
}

/// Shuffle or repeat: a button with a dot under it while it's on. Returns whether it was clicked.
fn mode_btn(ui: &mut Ui, c: Pos2, big: bool, glyph: &str, on: bool, tip: &str, id: Id) -> bool {
    let (d, size, dot) = if big { (40.0, 16.0, 15.0) } else { (36.0, 14.5, 14.0) };
    let clicked = icon_btn(ui, c, d, (glyph, size), on, tip, id).clicked();
    if on {
        ui.painter().circle_filled(c + vec2(0.0, dot), 2.0, tone().live);
    }
    clicked
}
