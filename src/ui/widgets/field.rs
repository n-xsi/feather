//! Text fields.

use crate::ui::{prelude::*, surface::edge};

/// A text field with a magnifier, and a cross that empties it.
pub fn search_field(ui: &mut Ui, text: &mut String, id: &str, hint: &str, w: f32, h: f32, focus: bool) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
    let id = Id::unique(("search_field", id));
    let focused = ui.memory(|m| m.has_focus(id));
    field_back(ui, rect, id, focused, if h > 36.0 { R_CARD } else { R_CTRL });
    let mark = pos2(rect.left() + h * 0.46, rect.center().y);
    ui.painter().text(mark, Align2::CENTER_CENTER, ic::SEARCH, icon(h * 0.36), tone().dim);
    let clear = !text.is_empty();
    let font = typed(text, if h > 36.0 { 14.5 } else { 13.5 });
    let right = rect.right() - if clear { 34.0 } else { 12.0 };
    let inner = Rect::from_min_max(pos2(rect.left() + h * 0.88, rect.top()), pos2(right, rect.bottom()));
    let edit = egui::TextEdit::singleline(text)
        .id(id)
        .hint_text(egui::RichText::new(hint).color(tone().dim))
        .frame(Frame::NONE)
        .font(font)
        .text_color(TEXT)
        .align(Align2::LEFT_CENTER)
        .desired_width(inner.width());
    let mut resp = put(ui, inner, edit);
    if clear {
        let c = pos2(rect.right() - 19.0, rect.center().y);
        if icon_btn(ui, c, 26.0, (ic::CLOSE, 9.0), false, "Clear", id.with("clear")).clicked() {
            text.clear();
            resp.mark_changed();
            resp.request_focus();
        }
    }
    if focus {
        resp.request_focus();
    }
    resp
}

/// A plain text field for words.
pub fn text_field(ui: &mut Ui, text: &mut String, hint: &str, w: f32) -> Response {
    let font = typed(text, 14.0);
    plain(ui, text, hint, w, |edit| edit.font(font))
}

/// A plain text field for codes and keys; `secret` hides what's typed.
pub fn plain_field(ui: &mut Ui, text: &mut String, hint: &str, w: f32, secret: bool) -> Response {
    plain(ui, text, hint, w, |edit| edit.font(FontId::monospace(13.0)).password(secret))
}

fn plain(
    ui: &mut Ui,
    text: &mut String,
    hint: &str,
    w: f32,
    make: impl FnOnce(egui::TextEdit) -> egui::TextEdit,
) -> Response {
    let (rect, _) = ui.allocate_exact_size(vec2(w, 36.0), Sense::hover());
    let id = ui.scope_id().with(("field", hint));
    let focused = ui.memory(|m| m.has_focus(id));
    field_back(ui, rect, id, focused, R_CTRL);
    let inner = rect.shrink2(vec2(12.0, 0.0));
    let edit = egui::TextEdit::singleline(text)
        .id(id)
        .hint_text(egui::RichText::new(hint).font(body(13.5)).color(tone().dim))
        .frame(Frame::NONE)
        .text_color(TEXT)
        .align(Align2::LEFT_CENTER)
        .desired_width(inner.width());
    put(ui, inner, make(edit))
}

/// Like `ui.put`, without moving where the next widget goes.
fn put(ui: &mut Ui, r: Rect, edit: egui::TextEdit) -> Response {
    ui.new_child(egui::UiBuilder::new().max_rect(r)).put(r, edit)
}

fn field_back(ui: &Ui, rect: Rect, id: Id, focused: bool, r: u8) {
    let t = hover_t(ui, id, focused || ui.rect_contains_pointer(rect));
    ui.painter().rect_filled(rect, r, lerp_color(tone().raised, tone().lifted, t * 0.6));
    edge(ui, rect, r);
    if focused {
        ui.painter().rect_stroke(rect, r, Stroke::new(1.5, tone().dim), egui::StrokeKind::Inside);
    }
}
