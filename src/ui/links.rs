//! Text that leads somewhere.

use crate::ui::prelude::*;

/// Text that leads somewhere: lit and underlined under the pointer.
pub fn text_link(ui: &mut Ui, at: Pos2, g: Arc<Galley>, id: Id) -> Response {
    let r = Rect::from_min_size(at, g.size());
    let resp = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
    if resp.hovered() {
        ui.painter().galley_with_override_text_color(r.min, g, TEXT);
        ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, TEXT));
    } else {
        ui.painter().galley(r.min, g, TEXT);
    }
    resp
}

/// How the names of a song's artists are written.
pub struct Names {
    pub font: FontId,
    pub color: Color32,
    pub max_w: f32,
}

impl App {
    /// Text that leads to a page, if it's known to which.
    pub fn page_link(&mut self, ui: &mut Ui, at: Pos2, g: Arc<Galley>, to: Option<Route>, id: Id) {
        let Some(to) = to else {
            ui.painter().galley(at, g, TEXT);
            return;
        };
        if text_link(ui, at, g, id).clicked() {
            self.open(to);
        }
    }

    /// A song's artists after each other, each leading to their page, cut off where there's no more
    /// room.
    pub fn artist_links(&mut self, ui: &mut Ui, at: Pos2, artists: &[model::ArtistRef], look: Names, id: Id) {
        let Names { font, color, max_w } = look;
        let mut x = at.x;
        let right = at.x + max_w;
        for (i, a) in artists.iter().enumerate() {
            if x >= right - 8.0 {
                break;
            }
            let g = line_galley(ui, &a.name, font.clone(), color, right - x);
            let here = pos2(x, at.y);
            x += g.size().x;
            let to = (!a.id.is_empty()).then(|| Route::Artist(a.id.clone()));
            self.page_link(ui, here, g, to, id.with(("artist", i)));
            if i + 1 < artists.len() {
                let comma = ui.painter().layout_no_wrap(", ".into(), font.clone(), color);
                let w = comma.size().x;
                ui.painter().galley(pos2(x, at.y), comma, color);
                x += w;
            }
        }
    }
}
