//! Lyrics without times: plain text to scroll through.

use super::{lane::lane_galley, mostly_rtl};
use crate::ui::prelude::*;
use egui::scroll_area::ScrollBarVisibility;

pub fn plain_sheet(ui: &mut Ui, area: Rect, lines: &[String], size: f32, uri: &str) {
    let rtl = mostly_rtl(lines.iter().map(String::as_str));
    egui::ScrollArea::vertical()
        .id_salt(("plain-lyrics", uri))
        .auto_shrink([false, false])
        .scroll_bar_visibility(ScrollBarVisibility::AlwaysHidden)
        .show(ui, |ui| {
            ui.add_space(area.height() * 0.12);
            for line in lines {
                if line.is_empty() {
                    ui.add_space(size * 0.7);
                    continue;
                }
                let g = lane_galley(ui, line, &heavy(size * 0.8), area.width(), rtl);
                let (r, _) = ui.allocate_exact_size(vec2(area.width(), g.size().y), Sense::hover());
                // They fade out towards the sheet's edges.
                let rim = (r.center().y - area.top()).min(area.bottom() - r.center().y) - r.height() / 2.0;
                let col = Color32::from_white_alpha((smooth(rim / 60.0) * 225.0) as u8);
                ui.painter().galley(pos2(if rtl { r.right() } else { r.left() }, r.top()), g, col);
                ui.add_space(size * 0.35);
            }
            ui.add_space(area.height() * 0.3);
        });
}
