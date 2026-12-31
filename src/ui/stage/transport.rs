//! The full-screen player's progress and transport.

use crate::ui::{prelude::*, stage::Backdrop};

impl App {
    /// Progress, `w` wide and centred on `at`, then the transport row with the volume button at its
    /// end.
    pub(super) fn stage_transport(&mut self, ui: &mut Ui, at: Pos2, w: f32, backdrop: Backdrop) {
        let (l, r) = (at.x - w / 2.0, at.x + w / 2.0);
        let dur = self.pb.track.as_ref().map_or(0, |t| t.duration_ms);
        let now = (self.progress(dur) * dur as f32) as u64;
        self.stage_progress(ui, Rect::from_min_max(pos2(l, at.y - 8.0), pos2(r, at.y + 8.0)), dur);
        let time = |x: f32, align: Align2, ms: u64| {
            let col = Color32::from_white_alpha(160);
            ui.painter().text(pos2(x, at.y + 14.0), align, model::fmt_ms(ms), semi(11.5), col)
        };
        time(l, Align2::LEFT_TOP, now);
        let end = time(r, Align2::RIGHT_TOP, dur);

        // The volume button sits under the song's length; the others close up if that's tight.
        let (c, vx) = (pos2(at.x, at.y + 66.0), end.center().x);
        let step = ((vx - c.x - 46.0) / 130.0).clamp(0.6, 1.0);
        self.stage_controls(ui, c, step);
        self.stage_volume(ui, pos2(vx, c.y), backdrop);
    }

    /// The song's progress, with a knob.
    fn stage_progress(&mut self, ui: &mut Ui, rect: Rect, dur: u64) {
        let shown = self.progress(dur);
        let resp = ui.interact(rect, Id::unique("fs-seek"), Sense::click_and_drag());
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        self.stage.rest.held |= resp.hovered() || resp.dragged();
        let at = if resp.is_pointer_button_down_on() || resp.dragged() || resp.clicked() || resp.drag_stopped() {
            let p = resp.interact_pointer_pos().or(ui.ctx().pointer_latest_pos());
            p.map(|p| ((p.x - rect.left()) / rect.width()).clamp(0.0, 1.0))
        } else {
            None
        };
        // (Where it's let go counts, not where it last was before that.)
        self.seek_drag = at.filter(|_| dur > 0).or(self.seek_drag);
        self.seek_with(&resp, at, dur);

        let hot = resp.hovered() || resp.dragged();
        let line = Rect::from_center_size(rect.center(), vec2(rect.width(), 4.0));
        let done = Rect::from_min_size(line.min, vec2(line.width() * at.unwrap_or(shown), line.height()));
        let fill = if hot { stage::ACCENT_HOT } else { stage::ACCENT };
        let p = ui.painter();
        p.rect_filled(line, 2, stage::LINE_STRONG);
        p.rect_filled(done, 2, fill);
        let knob = pos2(done.right(), line.center().y);
        p.circle_filled(knob, if hot { 7.0 } else { 6.0 }, if hot { Color32::WHITE } else { fill });
        p.circle_filled(knob, if hot { 3.0 } else { 2.5 }, stage::PANEL);
    }

    /// Shuffle, previous, play, next and repeat around `c`; `step` below 1 brings them closer.
    fn stage_controls(&mut self, ui: &mut Ui, c: Pos2, step: f32) {
        let at = |dx: f32| c + vec2(dx * step, 0.0);
        let shuffle = self.pb.shuffle;
        if self.stage_control(ui, at(-130.0), ic::SHUFFLE, Some(shuffle), "Shuffle", "fs-shuffle") {
            self.cmd(Cmd::Shuffle(!shuffle));
        }
        if self.stage_control(ui, at(-66.0), ic::PREV, None, "Previous", "fs-prev") {
            self.cmd(Cmd::Prev);
        }
        if self.stage_control(ui, at(66.0), ic::NEXT, None, "Next", "fs-next") {
            self.cmd(Cmd::Next);
        }
        let repeat = self.pb.repeat;
        let (glyph, tip) = match repeat {
            Repeat::Off => (ic::REPEAT_ALL, "Enable repeat"),
            Repeat::All => (ic::REPEAT_ALL, "Enable repeat one"),
            Repeat::One => (ic::REPEAT_ONE, "Disable repeat"),
        };
        if self.stage_control(ui, at(130.0), glyph, Some(repeat != Repeat::Off), tip, "fs-repeat") {
            self.cmd(Cmd::Repeat(repeat.next()));
        }

        let r = Rect::from_center_size(c, vec2(62.0, 62.0));
        let resp = ui.interact(r, Id::unique("fs-play"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        ui.painter().circle_filled(c, if resp.hovered() { 32.0 } else { 31.0 }, Color32::WHITE);
        play_glyph(ui.painter(), c, 15.0, self.pb.playing, stage::BG);
        self.stage.rest.held |= resp.hovered();
        if resp.clicked() {
            self.cmd(Cmd::TogglePause);
        }
    }

    /// A button of the transport. One that's switched on or off (`on`) is dim while it's off, and
    /// has a dot under it while it's on. Returns whether it was clicked.
    fn stage_control(&mut self, ui: &mut Ui, c: Pos2, glyph: &str, on: Option<bool>, tip: &str, id: &str) -> bool {
        let resp = ui
            .interact(Rect::from_center_size(c, vec2(40.0, 40.0)), Id::unique(id), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(tip);
        let lit = on.unwrap_or(true) || resp.hovered();
        let col = if lit { TEXT } else { Color32::from_white_alpha(120) };
        ui.painter().text(c, Align2::CENTER_CENTER, glyph, icon(17.0), col);
        if on == Some(true) {
            ui.painter().circle_filled(c + vec2(0.0, 17.0), 2.0, stage::ACCENT_HOT);
        }
        self.stage.rest.held |= resp.hovered();
        resp.clicked()
    }
}
