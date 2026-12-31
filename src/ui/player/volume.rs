//! The volume: its slider in the bar, and what the full-screen player's has in common with it.

use crate::ui::prelude::*;

/// Up to this it's muted.
const SILENT: f32 = 0.001;

impl App {
    /// A mute button centred on `at`, and a slider in `line` if that has room. The wheel works on both.
    pub(super) fn volume(&mut self, ui: &mut Ui, at: Pos2, line: Rect) {
        let v = self.pb.volume;
        let tip = if v > SILENT { "Mute" } else { "Unmute" };
        let mute = icon_btn(ui, at, 36.0, (volume_glyph(v), 14.5), false, tip, Id::unique("bar-mute"));
        if mute.clicked() {
            self.toggle_mute();
        }
        let on_slider = line.width() > 0.0 && self.volume_slider(ui, line);
        self.wheel_volume(ui, mute.hovered() || on_slider);
    }

    /// Returns whether the pointer is on it.
    fn volume_slider(&mut self, ui: &mut Ui, line: Rect) -> bool {
        let id = Id::unique("bar-volume");
        let resp = ui.interact(line, id, Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
        if let Some(p) = slid_to(&resp) {
            self.set_volume((p.x - line.left()) / line.width());
        }
        let t = hover_t(ui, id, resp.hovered() || resp.dragged());
        let (y, p) = (line.center().y, ui.painter());
        let bar = |w: f32| Rect::from_min_size(pos2(line.left(), y - 2.0), vec2(w, 4.0));
        let w = line.width() * self.pb.volume.clamp(0.0, 1.0);
        p.rect_filled(bar(line.width()), 2, tone().lifted);
        p.rect_filled(bar(w), 2, lerp_color(tone().dim, TEXT, t));
        if t > 0.0 {
            p.circle_filled(pos2(line.left() + w, y), 6.0 * t, TEXT);
        }
        resp.hovered()
    }

    /// The wheel changes the volume while the pointer is `over` it.
    pub fn wheel_volume(&mut self, ui: &Ui, over: bool) {
        let wheel = if over { ui.input(|i| i.smooth_scroll_delta.y) } else { 0.0 };
        if wheel != 0.0 {
            self.set_volume(self.pb.volume + wheel / 600.0);
        }
    }

    pub fn set_volume(&mut self, v: f32) {
        let v = v.clamp(0.0, 1.0);
        if (v - self.pb.volume).abs() > 0.002 || (v != self.pb.volume && (v == 0.0 || v == 1.0)) {
            self.pb.volume = v;
            self.cmd(Cmd::Volume(v));
        }
    }

    /// Mute, or go back to how loud it was before.
    pub fn toggle_mute(&mut self) {
        if self.pb.volume > SILENT {
            self.vol_before_mute = self.pb.volume;
            self.cmd(Cmd::Volume(0.0));
        } else {
            self.cmd(Cmd::Volume(self.vol_before_mute.max(0.05)));
        }
    }
}

/// Where the pointer is on a slider, while it's pressed on it.
pub fn slid_to(slider: &Response) -> Option<Pos2> {
    let held = slider.is_pointer_button_down_on() || slider.dragged();
    slider.interact_pointer_pos().filter(|_| held)
}

pub fn volume_glyph(v: f32) -> &'static str {
    match v {
        v if v <= SILENT => ic::MUTE,
        v if v < 0.33 => ic::VOL1,
        v if v < 0.66 => ic::VOL2,
        _ => ic::VOL3,
    }
}
