//! The sidebar's places: Home, the library, and what's under "Your music".

use super::LibKind;
use crate::ui::prelude::*;

/// Height of a place, and of one on the rail.
const NAV_H: f32 = 40.0;
const RAIL_H: f32 = 44.0;

struct Place {
    glyph: &'static str,
    label: &'static str,
    to: Route,
}

const fn place(glyph: &'static str, label: &'static str, to: Route) -> Place {
    Place { glyph, label, to }
}

/// The last five are "Your music".
static PLACES: [Place; 7] = [
    place(ic::HOME, "Home", Route::Home),
    place(ic::LIBRARY, "Library", Route::Library(None)),
    place(ic::HEART, "Liked songs", Route::Liked),
    place(ic::ALBUM, "Albums", Route::Library(Some(LibKind::Album))),
    place(ic::PERSON, "Artists", Route::Library(Some(LibKind::Artist))),
    place(ic::CLOCK, "Recently played", Route::History),
    place(ic::FOLDER, "Local files", Route::Local),
];

/// Height of all of them, with the heading of the list below.
pub fn height(folded: bool) -> f32 {
    if folded { 6.0 * RAIL_H } else { 7.0 * NAV_H + 70.0 }
}

impl App {
    /// The one that's open has a field behind it, which slides to the next.
    pub(super) fn side_places(&mut self, ui: &mut Ui, folded: bool) {
        let top = ui.cursor().top();
        // The rail has no room for all of them; Library leads to the others.
        let shown = |p: &Place| !folded || !matches!(p.to, Route::Library(Some(_)));
        let open = PLACES.iter().position(|p| shown(p) && self.is_open(&p.to));
        let back = ui.painter().add(egui::Shape::Noop);
        let mut behind = None;
        for (i, place) in PLACES.iter().enumerate().filter(|(_, p)| shown(p)) {
            if i == 2 && !folded {
                side_label(ui, "Your music");
            }
            let size = vec2(ui.available_width(), if folded { RAIL_H } else { NAV_H });
            let (r, _) = ui.allocate_exact_size(size, Sense::hover());
            let r =
                if folded { Rect::from_center_size(r.center(), vec2(46.0, 40.0)) } else { r.shrink2(vec2(10.0, 1.0)) };
            if open == Some(i) {
                behind = Some(r);
            }
            if self.side_place(ui, r, place, open == Some(i), folded).clicked() {
                self.open_place(&place.to);
            }
        }
        if let Some((r, lit)) = slide(ui, top, behind, folded) {
            let fill = tone().raised.gamma_multiply(lit);
            ui.painter().set(back, egui::epaint::RectShape::filled(r, R_CTRL, fill));
        }
    }

    fn side_place(&self, ui: &mut Ui, r: Rect, place: &Place, open: bool, folded: bool) -> Response {
        let Place { glyph, label, to } = place;
        let id = Id::unique(("side-place", label, folded));
        let resp = ui.interact(r, id, Sense::click());
        let t = if open { 1.0 } else { hover_t(ui, id, resp.hovered()) };
        let c = if folded { r.center() } else { pos2(r.left() + 21.0, r.center().y) };
        ui.painter().text(c, Align2::CENTER_CENTER, *glyph, icon(15.0), lerp_color(tone().dim, TEXT, t));
        describe(&resp, label);
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        if folded {
            return resp.on_hover_text(*label);
        }
        let col = lerp_color(lerp_color(tone().dim, TEXT, 0.55), TEXT, t);
        ui.painter().text(pos2(r.left() + 44.0, r.center().y), Align2::LEFT_CENTER, *label, semi(14.0), col);
        if to.key().is_some_and(|k| self.is_ctx(&k)) {
            playing_bars(ui, pos2(r.right() - 18.0, r.center().y), self.pb.playing);
        }
        resp
    }

    fn open_place(&mut self, to: &Route) {
        if *to == Route::Home {
            self.be.send(Cmd::Home);
        }
        self.open(to.clone());
    }

    /// Whether the page that's open is this place.
    fn is_open(&self, to: &Route) -> bool {
        match (&self.nav.route, to) {
            (Route::Library(Some(LibKind::Playlist)), Route::Library(None)) => true,
            (route, to) => route == to,
        }
    }
}

/// Where the field behind the open place is this frame, and how much it shows. `top` is where the
/// places start, `behind` the open one.
fn slide(ui: &Ui, top: f32, behind: Option<Rect>, folded: bool) -> Option<(Rect, f32)> {
    let id = Id::unique(("side-pill", folded));
    let lit = ui.ctx().animate_bool_with_time(id, behind.is_some(), 0.14);
    // (Without an open place, it fades out where it was.)
    let y = behind.map_or_else(|| ui.data(|d| d.get_temp(id.with("y"))).unwrap_or(0.0), |r| r.top() - top);
    ui.data_mut(|d| d.insert_temp(id.with("y"), y));
    let y = top + ui.ctx().animate_value_with_time(id.with("slide"), y, if lit < 0.5 { 0.0 } else { 0.14 });
    let x = behind.map_or(ui.max_rect().x_range().shrink(10.0), |r| r.x_range());
    let r = Rect::from_x_y_ranges(x, y..=y + if folded { 40.0 } else { NAV_H - 2.0 });
    (lit > 0.0).then_some((r, lit))
}

/// A quiet label over a group of places.
fn side_label(ui: &mut Ui, t: &str) {
    ui.add_space(10.0);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    ui.painter().text(pos2(r.left() + 22.0, r.center().y), Align2::LEFT_CENTER, t, semi(12.5), tone().faint);
}
