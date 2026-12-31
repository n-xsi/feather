//! Rows of the menus that open on a click, and buttons that open one.

use crate::ui::{prelude::*, surface::edge};

/// Width for a menu row: just its content while egui measures the menu (its sizing pass),
/// then the menu's full width, so every row's highlight lines up.
pub fn menu_row_width(ui: &Ui, content: f32) -> f32 {
    if ui.is_sizing_pass() { content } else { ui.available_width().max(content) }
}

pub fn menu_item(ui: &mut Ui, glyph: &str, label: &str) -> Response {
    menu_row(ui, Some(glyph), label)
}

/// `menu_item` that closes the menu when it's clicked, and returns whether it was.
pub fn menu_pick(ui: &mut Ui, glyph: &str, label: &str) -> bool {
    let picked = menu_item(ui, glyph, label).clicked();
    if picked {
        ui.close();
    }
    picked
}

/// A menu row without an icon, for lists of names.
pub fn menu_name(ui: &mut Ui, name: &str) -> Response {
    menu_row(ui, None, name)
}

fn menu_row(ui: &mut Ui, glyph: Option<&str>, label: &str) -> Response {
    let g = line_galley(ui, label, body(13.5), TEXT, 240.0);
    let x = if glyph.is_some() { 38.0 } else { 12.0 };
    let w = menu_row_width(ui, x + g.size().x + 20.0);
    ui.spacing_mut().item_spacing.y = 1.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(w, 34.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 7, tone().menu_hot);
    }
    if let Some(glyph) = glyph {
        let col = if resp.hovered() { TEXT } else { tone().dim };
        ui.painter().text(pos2(rect.left() + 19.0, rect.center().y), Align2::CENTER_CENTER, glyph, icon(13.0), col);
    }
    ui.painter().galley(pos2(rect.left() + x, rect.center().y - g.size().y / 2.0), g, TEXT);
    describe(&resp, label);
    resp
}

/// The menu of a row or card: it opens from its three dots (`more`), or with a right-click anywhere
/// on it.
pub fn row_menu(row: &Response, more: &Response, mut add: impl FnMut(&mut Ui)) {
    egui::Popup::menu(more).id(row.id.with("menu")).show(&mut add);
    row.context_menu(add);
}

/// Whether that menu is open.
pub fn menu_open(ui: &Ui, row: &Response) -> bool {
    row.context_menu_opened() || egui::Popup::is_id_open(ui.ctx(), row.id.with("menu"))
}

/// A quiet label over a group in a menu.
pub fn small_label(ui: &mut Ui, t: &str) {
    let g = ui.painter().layout_no_wrap(t.to_owned(), semi(12.0), tone().faint);
    let w = menu_row_width(ui, g.size().x + 20.0);
    let (r, _) = ui.allocate_exact_size(vec2(w, 26.0), Sense::hover());
    ui.painter().galley(pos2(r.left() + 10.0, r.center().y - g.size().y / 2.0), g, TEXT);
}

/// A menu row that opens another menu beside it.
pub fn sub_menu(ui: &mut Ui, glyph: &str, label: &str, add: impl FnOnce(&mut Ui)) {
    let resp = menu_item(ui, glyph, label);
    let open = egui::containers::menu::SubMenu::new().show(ui, &resp, add).is_some();
    let arrow = Rect::from_center_size(resp.rect.right_center() - vec2(10.0, 0.0), vec2(12.0, 14.0));
    let col = if open { TEXT } else { tone().dim };
    ui.painter().add(egui::containers::menu::SubMenuButton::arrow_shape(arrow, col));
}

/// A button showing one of several choices, which opens the rest as a menu. Returns whether
/// another one was picked.
pub fn choice<T: Copy + PartialEq>(ui: &mut Ui, cur: &mut T, all: &[(T, &str)]) -> bool {
    let label = all.iter().find(|(v, _)| v == cur).map_or("", |(_, l)| *l);
    // As wide as its longest choice, so it stays put when that changes.
    let w = all.iter().map(|(_, l)| text_width(ui, l, semi(13.5))).fold(0.0, f32::max) + 50.0;
    let (r, resp) = ui.allocate_exact_size(vec2(w, 36.0), Sense::click());
    let fill = lerp_color(tone().raised, tone().lifted, hover_t(ui, resp.id, resp.hovered()));
    ui.painter().rect_filled(r, R_CTRL, fill);
    edge(ui, r, R_CTRL);
    ui.painter().text(pos2(r.left() + 14.0, r.center().y), Align2::LEFT_CENTER, label, semi(13.5), TEXT);
    let arrow = pos2(r.right() - 17.0, r.center().y + 1.0);
    ui.painter().text(arrow, Align2::CENTER_CENTER, ic::DOWN, icon(9.0), tone().dim);
    describe(&resp, label);
    let mut picked = false;
    egui::Popup::menu(&resp).show(|ui| {
        for (v, l) in all {
            if menu_item(ui, if v == cur { ic::CHECK } else { "" }, l).clicked() {
                picked = v != cur;
                *cur = *v;
                ui.close();
            }
        }
    });
    let _ = resp.on_hover_cursor(CursorIcon::PointingHand);
    picked
}
