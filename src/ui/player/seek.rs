//! The song's progress, and moving to another part of it.

use crate::ui::prelude::*;
use egui::{emath::GuiRounding as _, epaint::RectShape};

impl App {
    /// How far the song is, 0..1, or where it would go while its progress is being dragged. `dur` is
    /// its length.
    pub fn progress(&self, dur: u64) -> f32 {
        let now = if dur > 0 { (self.clock.ms() / dur as f64) as f32 } else { 0.0 };
        self.seek_drag.unwrap_or(now).clamp(0.0, 1.0)
    }

    /// Go to another part of the song. That shows right away: the player's word on it comes a moment
    /// later.
    pub fn seek_to(&mut self, ms: u64) {
        self.pb.set_position(ms);
        self.clock.jump(ms);
        self.cmd(Cmd::Seek(ms));
    }

    /// While the song plays, draw again once the end of a progress line this wide has moved by half a
    /// pixel: that looks smooth, and is a lot less work than drawing all the time.
    pub fn keep_moving(&self, ui: &Ui, width: f32, dur: u64) {
        if self.pb.playing && dur > 0 {
            let halves = width * ui.ctx().pixels_per_point() * 2.0;
            let ms = (dur as f32 / halves.max(1.0)).clamp(16.0, 250.0);
            ui.ctx().request_repaint_after(Duration::from_millis(ms as u64));
        }
    }

    /// Clicking or dragging a progress bar goes to another part of the song. `at` is how far along the
    /// bar the pointer is, 0..1.
    pub fn seek_with(&mut self, bar: &Response, at: Option<f32>, dur: u64) {
        if dur == 0 {
            return;
        }
        if bar.is_pointer_button_down_on() || bar.dragged() {
            self.seek_drag = at.or(self.seek_drag);
        }
        if (bar.drag_stopped() || bar.clicked())
            && let Some(f) = self.seek_drag.take().or(at)
        {
            self.seek_to((f * dur as f32) as u64);
        }
    }

    /// The song's progress along the bar's top edge. Under the pointer it says which moment that
    /// would be.
    pub(super) fn seek_line(&mut self, ui: &mut Ui, bar: Rect, dur: u64) {
        let (x, y) = (bar.x_range().shrink(R_PAGE as f32), bar.top());
        let id = Id::unique("seek");
        let hit = Rect::from_min_max(pos2(x.min - 4.0, y - 8.0), pos2(x.max + 4.0, y + 8.0));
        let resp = ui.interact(hit, id, if dur > 0 { Sense::click_and_drag() } else { Sense::hover() });
        let pointer = resp.interact_pointer_pos().or(resp.hover_pos());
        let at = pointer.map(|p| ((p.x - x.min) / x.span()).clamp(0.0, 1.0));
        self.seek_with(&resp, at, dur);

        let hot = dur > 0 && (resp.hovered() || resp.dragged());
        let t = hover_t(ui, id, hot);
        let h = 3.0 + 2.0 * t;
        let p = ui.painter();
        let line = |to: f32| Rect::from_min_max(pos2(x.min, y - h / 2.0), pos2(to, y + h / 2.0));
        let knob = x.min + x.span() * self.progress(dur);
        progress_line(p, line(x.max), h / 2.0, knob, [tone().lifted, tone().live]);
        if t > 0.0 {
            p.circle_filled(pos2(knob, y), 6.5 * t, TEXT);
        }
        if let Some(f) = at.filter(|_| hot) {
            let g = p.layout_no_wrap(model::fmt_ms((f * dur as f32) as u64), digits(12.5), TEXT);
            let c = pos2((x.min + x.span() * f).clamp(x.min + 20.0, x.max - 20.0), y - 24.0);
            p.rect_filled(Rect::from_center_size(c, g.size() + vec2(18.0, 10.0)), 7, tone().menu_hot);
            p.galley(c - g.size() / 2.0, g, TEXT);
        }
        let _ = resp.on_hover_cursor(CursorIcon::PointingHand);
        self.keep_moving(ui, x.span(), dur);
    }
}

/// A line in the first colour, filled up to `end` with the second. The end moves by parts of a pixel:
/// in whole ones, it would be seen to hop.
pub fn progress_line(p: &Painter, line: Rect, round: f32, end: f32, [back, fill]: [Color32; 2]) {
    p.rect_filled(line, round, back);
    let mut done = line.round_to_pixels(p.pixels_per_point());
    done.max.x = end;
    p.add(RectShape::filled(done, round, fill).with_round_to_pixels(false));
}
