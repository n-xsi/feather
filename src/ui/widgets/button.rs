//! Buttons.

use crate::ui::{prelude::*, surface::edge};

/// How a button looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Look {
    /// The main thing to do here. At most one on a page.
    Main,
    /// Anything else.
    Soft,
}

/// What's drawn before a button's label.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lead {
    Nothing,
    /// Play, or pause while playing.
    Play(bool),
}

impl Lead {
    fn width(self) -> f32 {
        if self == Lead::Nothing { 0.0 } else { 24.0 }
    }
}

/// A button filling `rect`.
pub fn button(ui: &mut Ui, rect: Rect, lead: Lead, label: &str, look: Look, id: Id) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    paint_button(ui, resp, lead, label, look, true)
}

/// How wide a button with this label likes to be.
pub fn button_w(ui: &Ui, lead: Lead, label: &str) -> f32 {
    (text_width(ui, label, semi(13.5)) + 32.0 + lead.width()).max(64.0)
}

/// A button as wide as its label, placed by the layout.
pub fn btn(ui: &mut Ui, label: &str, look: Look, enabled: bool) -> Response {
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (_, resp) = ui.allocate_exact_size(vec2(button_w(ui, Lead::Nothing, label), 36.0), sense);
    paint_button(ui, resp, Lead::Nothing, label, look, enabled)
}

fn paint_button(ui: &Ui, resp: Response, lead: Lead, label: &str, look: Look, enabled: bool) -> Response {
    let (t, rect) = (tone(), resp.rect);
    let (rest, hot, ink) = match look {
        _ if !enabled => (t.hover, t.hover, t.faint),
        Look::Main => (TEXT, Color32::WHITE, INK),
        Look::Soft => (t.raised, t.lifted, TEXT),
    };
    let mut fill = lerp_color(rest, hot, hover_t(ui, resp.id, enabled && resp.hovered()));
    if enabled && resp.is_pointer_button_down_on() {
        fill = lerp_color(fill, t.page, 0.18);
    }
    let p = ui.painter();
    let (round, size) = if rect.height() > 40.0 { (R_CARD, 14.5) } else { (R_CTRL, 13.5) };
    p.rect_filled(rect, round, fill);
    if look == Look::Soft {
        edge(ui, rect, round);
    }
    let g = p.layout_no_wrap(label.to_owned(), semi(size), ink);
    let x = rect.center().x - (g.size().x + lead.width()) / 2.0;
    if let Lead::Play(playing) = lead {
        play_glyph(p, pos2(x + 7.0, rect.center().y), 11.0, playing, ink);
    }
    p.galley(pos2(x + lead.width(), rect.center().y - g.size().y / 2.0), g, ink);
    describe(&resp, label);
    if enabled { resp.on_hover_cursor(CursorIcon::PointingHand) } else { resp }
}

/// A round button showing only an icon (a glyph and its size), `d` wide, with a circle behind it
/// under the pointer. `on` marks what it stands for as switched on.
pub fn icon_btn(ui: &mut Ui, c: Pos2, d: f32, (glyph, size): (&str, f32), on: bool, tip: &str, id: Id) -> Response {
    let resp = ui.interact(Rect::from_center_size(c, Vec2::splat(d)), id, Sense::click());
    let t = hover_t(ui, id, resp.hovered());
    if t > 0.0 {
        ui.painter().circle_filled(c, d / 2.0, tone().raised.gamma_multiply(t));
    }
    let col = lerp_color(if on { TEXT } else { tone().dim }, TEXT, t);
    ui.painter().text(c, Align2::CENTER_CENTER, glyph, icon(size), col);
    describe(&resp, tip);
    resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tip)
}

/// Three dots that open a menu. Shown in `rest` until pointed at.
pub fn more_btn(ui: &mut Ui, c: Pos2, rest: Color32, id: Id) -> Response {
    let resp = ui.interact(Rect::from_center_size(c, vec2(30.0, 30.0)), id, Sense::click());
    let t = hover_t(ui, id, resp.hovered());
    if t > 0.0 {
        ui.painter().circle_filled(c, 15.0, tone().lifted.gamma_multiply(t));
    }
    let col = lerp_color(rest, TEXT, t);
    for dx in [-5.0, 0.0, 5.0] {
        ui.painter().circle_filled(c + vec2(dx, 0.0), 1.5, col);
    }
    describe(&resp, "More");
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// The round play or pause button over a cover.
pub fn play_dot(ui: &mut Ui, c: Pos2, d: f32, playing: bool, id: Id) -> Response {
    let resp = ui.interact(Rect::from_center_size(c, vec2(d, d)), id, Sense::click());
    let t = hover_t(ui, id, resp.hovered());
    ui.painter().circle_filled(c, d / 2.0 + t, lerp_color(TEXT, Color32::WHITE, t));
    play_glyph(ui.painter(), c, d * 0.3, playing, INK);
    describe(&resp, if playing { "Pause" } else { "Play" });
    resp.on_hover_cursor(CursorIcon::PointingHand)
}

/// Words that act, underlined under the pointer.
pub fn link(ui: &mut Ui, label: &str) -> Response {
    let g = ui.painter().layout_no_wrap(label.to_owned(), semi(13.0), TEXT);
    let (rect, resp) = ui.allocate_exact_size(g.size(), Sense::click());
    let col = if resp.hovered() { TEXT } else { tone().dim };
    ui.painter().text(rect.left_top(), Align2::LEFT_TOP, label, semi(13.0), col);
    if resp.hovered() {
        ui.painter().hline(rect.x_range(), rect.bottom(), Stroke::new(1.0, col));
    }
    describe(&resp, label);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}
