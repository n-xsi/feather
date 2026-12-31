//! egui's own style, for what isn't drawn by hand: menus, tooltips, text fields, scroll bars.

use super::{R_CARD, TEXT, Tones, body, tone};
use eframe::egui::{self, Color32, CornerRadius, FontId, Margin, Stroke, style::Widgets};

/// What stays the same whatever is playing, then the colours.
pub fn install_style(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.all_styles_mut(|style| {
        let s = &mut style.spacing;
        s.item_spacing = egui::vec2(8.0, 6.0);
        s.button_padding = egui::vec2(12.0, 6.0);
        // Menus wrap long rows at this width; rows themselves are sized to their text.
        s.menu_width = 280.0;
        s.scroll.bar_width = 8.0;
        s.scroll.floating = true;
    });
    color_style(ctx);
}

/// Give egui's style the colours of the moment.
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
        style.spacing.menu_margin = Margin::same(if t.stage { 5 } else { 6 });
        color_visuals(&mut style.visuals, t);
        color_widgets(&mut style.visuals.widgets, t);
    });
}

fn color_visuals(v: &mut egui::Visuals, t: Tones) {
    let r_menu = CornerRadius::same(if t.stage { 8 } else { R_CARD });
    v.dark_mode = true;
    v.override_text_color = Some(TEXT);
    v.panel_fill = t.frame[0];
    v.window_fill = t.raised;
    v.window_stroke = Stroke::new(1.0, if t.stage { t.line } else { t.lifted });
    v.window_corner_radius = r_menu;
    v.menu_corner_radius = r_menu;
    v.extreme_bg_color = t.raised;
    v.faint_bg_color = t.page;
    v.hyperlink_color = TEXT;
    v.selection.bg_fill = t.live.linear_multiply(0.35);
    v.selection.stroke = Stroke::new(1.0, t.live);
    v.slider_trailing_fill = true;
    v.window_shadow = egui::Shadow::NONE;
    // Menus lie over the page, and need to be told apart from it.
    v.popup_shadow = if t.stage {
        egui::Shadow::NONE
    } else {
        egui::Shadow { offset: [0, 8], blur: 24, spread: 0, color: Color32::from_black_alpha(90) }
    };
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
