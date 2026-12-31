//! The full-screen player's volume: a slider that rises from the mute button.

use super::ROUND;
use crate::ui::{
    player::{slid_to, volume_glyph},
    prelude::*,
    surface::Backdrop,
};

impl App {
    /// A mute button centred on `at`; pointing at it raises a slider above it. The wheel works on
    /// both.
    pub(super) fn stage_volume(&mut self, ui: &mut Ui, at: Pos2, backdrop: Backdrop) {
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        let button = Rect::from_center_size(at, vec2(40.0, 40.0));
        let panel = Rect::from_min_max(pos2(at.x - 23.0, button.top() - 180.0), pos2(at.x + 23.0, button.top() - 2.0));
        let rest = &mut self.stage.rest;
        // Once open it stays while the pointer is anywhere around the two.
        let near = if rest.volume_open { button.union(panel).expand(14.0) } else { button };
        let over = ui.is_enabled() && ctx.pointer_hover_pos().is_some_and(|p| near.contains(p));
        let dragging = ctx.is_being_dragged(Id::unique("fs-vol"));
        rest.volume_open = over || dragging || now < rest.volume_until;
        rest.held |= over || dragging;
        if now < rest.volume_until {
            ctx.request_repaint_after(Duration::from_secs_f64(rest.volume_until - now));
        }
        let open = ctx.animate_bool_with_time(Id::unique("fs-vol-open"), rest.volume_open, 0.16);
        if open > 0.0 {
            let up = smooth(open);
            let opacity = ui.opacity();
            self.volume_panel(ui, panel.translate(vec2(0.0, 10.0 * (1.0 - up))), up, backdrop);
            ui.set_opacity(opacity);
        }

        let resp = ui.interact(button, Id::unique("fs-mute"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let lit = resp.hovered() || self.stage.rest.volume_open;
        let col = if lit { TEXT } else { Color32::from_white_alpha(190) };
        ui.painter().text(at, Align2::CENTER_CENTER, volume_glyph(self.pb.volume), icon(17.0), col);
        if resp.clicked() {
            self.toggle_mute();
        }
        self.wheel_volume(ui, over);
    }

    /// The slider on its panel, with the volume as a number above it. `shown` is how far it has
    /// faded in.
    fn volume_panel(&mut self, ui: &mut Ui, panel: Rect, shown: f32, backdrop: Backdrop) {
        let slot = Rect::from_min_max(panel.min + vec2(0.0, 36.0), panel.max - vec2(0.0, 12.0));
        let resp = ui
            .interact(slot.expand2(vec2(0.0, 6.0)), Id::unique("fs-vol"), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::PointingHand);
        if let Some(p) = slid_to(&resp) {
            self.set_volume((slot.bottom() - p.y) / slot.height());
        }
        ui.set_opacity(ui.opacity() * shown);
        let v = self.pb.volume.clamp(0.0, 1.0);
        let (p, x) = (ui.painter(), panel.center().x);
        let fill = lerp_color(backdrop.at(panel.center()), Color32::BLACK, 0.35);
        p.rect_filled(panel, ROUND, fill);
        let line = Stroke::new(1.0, Color32::from_white_alpha(34));
        p.rect_stroke(panel, ROUND, line, egui::StrokeKind::Inside);
        let percent = format!("{}%", (v * 100.0).round());
        p.text(pos2(x, panel.top() + 18.0), Align2::CENTER_CENTER, percent, semi(11.5), TEXT);
        let track = Rect::from_center_size(slot.center(), vec2(4.0, slot.height()));
        p.rect_filled(track, 2, Color32::from_white_alpha(60));
        let knob = pos2(x, egui::lerp(slot.bottom()..=slot.top(), v));
        p.rect_filled(Rect::from_min_max(pos2(track.left(), knob.y), track.max), 2, Color32::WHITE);
        p.circle_filled(knob, if resp.hovered() || resp.dragged() { 7.0 } else { 6.0 }, Color32::WHITE);
    }
}
