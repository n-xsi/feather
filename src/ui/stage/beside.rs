//! What's beside the cover in the full-screen player: the lyrics, what plays next, or nothing.

use super::Backdrop;
use crate::ui::prelude::*;
use egui::scroll_area::ScrollBarVisibility;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Beside {
    Nothing,
    #[default]
    Lyrics,
    Queue,
}

impl App {
    /// Show something beside the full-screen player's cover, or put it away if it's there.
    pub fn show_beside(&mut self, what: Beside) {
        let same = self.stage.beside == what;
        self.stage.beside = if same { Beside::Nothing } else { what };
    }

    /// Whether the full-screen player is open, with room for something beside its cover.
    pub fn stage_has_room(&self, full: Rect) -> bool {
        self.stage.open && full.width() >= super::ROOM
    }

    /// The lyrics or the queue in `r`. They can be clicked if `live`.
    pub(super) fn stage_beside(&mut self, ui: &mut Ui, r: Rect, full: Rect, backdrop: Backdrop, live: bool) {
        // What it turns into fades in.
        let ctx = ui.ctx().clone();
        let shown = [Beside::Lyrics, Beside::Queue]
            .map(|b| ctx.animate_bool_with_time(Id::unique(("fs-beside", b as u8)), self.stage.beside == b, 0.2));
        match self.stage.beside {
            Beside::Nothing => {}
            Beside::Lyrics => {
                ui.set_opacity(smooth(shown[0]));
                // Larger in larger windows.
                let size = (full.height() * 0.046).min(r.width() * 0.085).clamp(24.0, 54.0);
                self.lyrics_sheet(ui, r, size, backdrop, live);
                let held = self.lyrics_credit(ui, pos2(r.left(), full.bottom() - 46.0));
                self.stage.rest.held |= held;
            }
            Beside::Queue => {
                ui.set_opacity(smooth(shown[1]));
                self.stage_queue(ui, r, full, backdrop, live);
            }
        }
        ui.set_opacity(1.0);
    }

    /// What plays next, in the middle of `r`.
    fn stage_queue(&mut self, ui: &mut Ui, r: Rect, full: Rect, backdrop: Backdrop, live: bool) {
        const FADE: f32 = 40.0;
        let k = (full.height() / 720.0 * 1.05).clamp(1.0, 1.4);
        let w = r.width().min(460.0 * k);
        let left = (r.center().x - w / 2.0).round();
        let top = (r.top() + 24.0 * k).max(full.top() + 84.0);
        ui.painter().text(pos2(left + 8.0, top), Align2::LEFT_TOP, "Up next", heavy(22.0 * k), TEXT);
        // (The scroll bar goes beside the rows.)
        let list = Rect::from_min_max(pos2(left, top + 36.0 * k), pos2(left + w + 14.0, r.bottom() + 24.0));

        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(list).id_salt("fs-queue"));
        inner.set_clip_rect(list.intersect(ui.clip_rect()));
        inner.spacing_mut().item_spacing.y = 0.0;
        if !live {
            inner.disable();
            inner.set_opacity(ui.opacity());
        }
        let area = egui::ScrollArea::vertical().id_salt("fs-queue").auto_shrink([false, false]);
        // The bar leaves with the controls.
        let bar = if live { ScrollBarVisibility::default() } else { ScrollBarVisibility::AlwaysHidden };
        let area = area.scroll_bar_visibility(bar);
        let out = area.show(&mut inner, |ui| {
            ui.set_max_width(w);
            self.after_now(ui, k);
            ui.add_space(FADE * 0.5);
        });
        // A menu that's open, or a row that's being moved, keeps the controls.
        self.stage.rest.held |= egui::Popup::is_any_open(ui.ctx()) || ui.ctx().dragged_id().is_some();
        fade_edges(&inner, &out, FADE, backdrop);
    }
}
