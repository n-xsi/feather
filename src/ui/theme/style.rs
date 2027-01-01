//! egui's own style, for menus, tooltips, text fields and scroll bars.

use super::{R_CARD, TEXT, Tones, body, tone};
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Stroke, style::Widgets};

pub fn install_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        let s = &mut style.spacing;
        s.item_spacing = egui::vec2(8.0, 6.0);
        s.button_padding = egui::vec2(12.0, 6.0);
        // where long rows wrap
        s.menu_width = 280.0;
        s.scroll.bar_width = 8.0;
        s.scroll.floating = true;
        // away from the panel's edge
        s.scroll.bar_outer_margin = 4.0;
    });
    color_style(ctx);
}

pub fn color_style(ctx: &egui::Context) {
    let t = tone();
    ctx.all_styles_mut(|style| {
        use egui::TextStyle::*;
        style.text_styles = [
            (Heading, body(22.0)),
            (Body, body(14.0)),
            (Button, body(14.0)),
            (Small, body(12.0)),
            (Monospace, FontId::monospace(13.0)),
        ]
        .into();
        style.spacing.menu_margin = Margin::same(6);
        color_visuals(&mut style.visuals, t);
        color_widgets(&mut style.visuals.widgets, t);
    });
}

fn color_visuals(v: &mut egui::Visuals, t: Tones) {
    let r_menu = CornerRadius::same(R_CARD);
    v.dark_mode = true;
    v.override_text_color = Some(TEXT);
    v.panel_fill = t.frame[0];
    v.window_fill = t.menu;
    v.window_stroke = Stroke::new(1.0, t.menu_hot);
    v.window_corner_radius = r_menu;
    v.menu_corner_radius = r_menu;
    v.extreme_bg_color = t.menu;
    v.faint_bg_color = t.page;
    v.hyperlink_color = TEXT;
    v.selection.bg_fill = t.live.linear_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, t.live);
    v.slider_trailing_fill = true;
    v.window_shadow = egui::Shadow::NONE;
    // or menus are hard to tell from the page
    v.popup_shadow = egui::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(90) };
}

fn color_widgets(w: &mut Widgets, t: Tones) {
    for (state, fill) in [
        (&mut w.noninteractive, t.page),
        (&mut w.inactive, t.raised),
        (&mut w.hovered, t.hover),
        (&mut w.active, t.lifted),
        (&mut w.open, t.lifted),
    ] {
        state.bg_fill = fill;
        state.weak_bg_fill = fill;
        state.corner_radius = CornerRadius::same(6);
        state.bg_stroke = Stroke::NONE;
        state.expansion = 0.0;
    }
    w.noninteractive.fg_stroke = Stroke::new(1.0, t.dim);
    w.noninteractive.bg_stroke = Stroke::new(1.0, t.line);
    w.inactive.fg_stroke = Stroke::new(1.0, t.dim);
    w.hovered.fg_stroke = Stroke::new(1.0, TEXT);
    w.active.fg_stroke = Stroke::new(1.0, TEXT);
}
