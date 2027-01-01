//! Small drawing helpers and widgets.

mod button;
mod edges;
mod field;
mod glyphs;
mod hover;
mod loading;
mod menu;
mod picture;
mod tabs;
mod text;

pub use button::{Lead, Look, btn, button, button_w, icon_btn, link, more_btn, play_dot};
pub use edges::{fade, fade_edges, focus_ring, rings, round_corners, soft_edges};
pub use field::{plain_field, search_field, text_field};
pub use glyphs::{drag_dots, liked_art, logo, mark, mark_height, play_glyph, playing_bars, private_dot, spinner};
pub use hover::{hover_fill, hover_ok, hover_t, pause_hover, pointed_at};
pub use loading::{bone, bone_cards, bone_rows};
pub use menu::{choice, menu_item, menu_name, menu_open, menu_pick, row_menu, small_label, sub_menu};
pub use picture::{art, art_dissolve, art_for, art_image, art_texture, cover_uv, prefetch, strips, strips_of};
pub use tabs::{Stay, segments, segments_fit, tabs};
pub use text::{
    empty, fit_title, initial, line_galley, page_title, plural, quiet, rtl_rows, section_head, text_pair, text_pair_in,
    text_width, title, two_lines, wrap_galley,
};

use crate::ui::prelude::*;

/// For screen readers
pub fn describe(resp: &Response, label: &str) {
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, resp.enabled(), label));
}

/// No matter where the cursor is
pub fn inside<R>(ui: &mut Ui, rect: Rect, add: impl FnOnce(&mut Ui) -> R) -> R {
    ui.scope_builder(egui::UiBuilder::new().max_rect(rect), add).inner
}
