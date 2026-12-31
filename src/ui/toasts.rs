//! Short messages at the bottom of the window.

use crate::ui::prelude::*;

impl App {
    /// Say something for a moment.
    pub fn toast(&mut self, text: impl Into<String>) {
        self.toasts.push((text.into(), Instant::now()));
    }

    /// Show the latest message over `page`.
    pub fn show_toasts(&mut self, ctx: &egui::Context, page: Rect) {
        const SHOWN: f32 = 3.5;
        self.toasts.retain(|(_, t)| t.elapsed().as_secs_f32() < SHOWN);
        let Some((msg, at)) = self.toasts.last() else { return };
        let screen = ctx.content_rect();
        let stage = tone().stage;
        // Over the lower part of the page, or low in the full-screen player.
        let offset = if stage {
            vec2(-60.0, -28.0)
        } else {
            vec2(page.center().x - screen.center().x, page.bottom() - 20.0 - screen.bottom())
        };
        let (fill, ink) = if stage { (stage::ACCENT, Color32::WHITE) } else { (TEXT, INK) };
        let age = at.elapsed().as_secs_f32();
        let shown = if stage { 1.0 } else { (age / 0.15).min((SHOWN - age) / 0.25).clamp(0.0, 1.0) };
        egui::Area::new(Id::unique("toast"))
            .order(egui::Order::Tooltip)
            .anchor(Align2::CENTER_BOTTOM, offset)
            .interactable(false)
            .show(ctx, |ui| {
                ui.set_opacity(shown);
                let round = if stage { 8 } else { R_CARD };
                Frame::new().fill(fill).corner_radius(round).inner_margin(Margin::symmetric(16, 10)).show(ui, |ui| {
                    ui.set_max_width(screen.width() * 0.5);
                    ui.label(wrap_galley(ui, msg, semi(14.0), ink, screen.width() * 0.5, 3));
                });
            });
        ctx.request_repaint_after(Duration::from_millis(if shown < 1.0 { 16 } else { 250 }));
    }
}
