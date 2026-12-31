//! Cards: a cover with a title and a line under it, in rows and grids.

mod kinds;
mod shelf;

pub use kinds::release_line;
pub use shelf::CardRow;

use crate::ui::prelude::*;

/// What a card shows.
pub struct Face<'a> {
    pub image: Option<&'a str>,
    /// Its cover is a circle, as it is for artists.
    pub round: bool,
    pub title: &'a str,
    pub subtitle: &'a str,
}

impl App {
    /// The card of a page, which opens when it's clicked.
    pub fn page_card(&mut self, ui: &mut Ui, rect: Rect, id: Id, to: Route, face: Face) {
        let key = to.key().unwrap_or_default();
        if self.card(ui, rect, id, &key, face).clicked() {
            self.open(to);
        }
    }

    /// A card whose button plays the list with this key.
    pub fn card(&mut self, ui: &mut Ui, rect: Rect, id: Id, key: &str, face: Face) -> Response {
        let here = self.is_ctx(key);
        let (card, play) = self.card_face(ui, rect, id, face, here);
        if play {
            self.play_or_pause(here, Act::PlayKey(key.to_owned()));
        }
        card
    }

    /// Draws a card; `here` is whether it's what's on now. Returns its response, and whether its
    /// play button was clicked.
    fn card_face(&self, ui: &mut Ui, rect: Rect, id: Id, face: Face, here: bool) -> (Response, bool) {
        let resp = ui.interact(rect, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        describe(&resp, face.title);
        let over = pointed_at(ui, rect);
        let lit = hover_t(ui, id, over);
        let cover = Rect::from_min_size(rect.min, vec2(rect.width(), rect.width()));
        let round = if face.round { (cover.width() / 2.0) as u8 } else { R_CARD };
        if face.image.is_none() && face.title == "Liked Songs" {
            liked_art(ui.painter(), cover, round);
        } else {
            art(ui, cover, face.image, round, if face.round { ic::PERSON } else { ic::NOTE });
        }
        shade_cover(ui, cover, round, lit);
        for (text, font, color, y) in [
            (face.title, semi(14.0), if here { tone().live } else { TEXT }, 11.0),
            (face.subtitle, body(12.5), tone().dim, 30.0),
        ] {
            let g = line_galley(ui, text, font, color, rect.width());
            ui.painter().galley(pos2(rect.left(), cover.bottom() + y), g, color);
        }

        // The button's spot always plays, even in a frame where hover is off and it isn't
        // drawn, so a click there never falls through to the card and opens it instead.
        let playing = here && self.pb.playing;
        let inset = if face.round { cover.width() * 0.17 } else { 30.0 };
        let c = cover.right_bottom() - vec2(inset, inset);
        let id = id.with("play");
        let play = if over || playing || lit > 0.0 {
            cover_play(ui, c, 40.0, playing, if playing { 1.0 } else { lit }, id)
        } else {
            ui.interact(Rect::from_center_size(c, vec2(40.0, 40.0)), id, Sense::click()).clicked()
        };
        (resp, play)
    }
}

/// Darkens a cover under the pointer, so that its play button stands out.
pub fn shade_cover(ui: &Ui, cover: Rect, round: u8, lit: f32) {
    if lit > 0.0 {
        ui.painter().rect_filled(cover, round, Color32::from_black_alpha((70.0 * lit) as u8));
    }
}

/// The play button on a cover, `d` wide, as visible as `shown` (0..1). Returns whether it was clicked.
pub fn cover_play(ui: &mut Ui, c: Pos2, d: f32, playing: bool, shown: f32, id: Id) -> bool {
    // Not in a `ui.scope`: that takes up space, so the page would jump as the button comes and goes.
    let before = ui.opacity();
    ui.multiply_opacity(shown);
    let clicked = play_dot(ui, c, d, playing, id).clicked();
    ui.set_opacity(before);
    clicked
}
