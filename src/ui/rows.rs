//! A song's row, the same in every list.

use crate::ui::{links::Names, prelude::*};

pub const ROW_H: f32 = 56.0;

#[derive(Default)]
pub struct RowLook {
    /// Number, or when it was played
    pub lead: String,
    /// Off in albums, they'd all be the same
    pub art: bool,
    /// Album or so, and its page. Only if there's room.
    pub side: Option<(String, Option<Route>)>,
    /// None for files and episodes, they get no heart
    pub liked: Option<bool>,
    /// None if it's another song, else whether it's playing
    pub now: Option<bool>,
    /// Can't be played
    pub off: bool,
    /// Can be dragged
    pub grip: bool,
    /// No artist, for pages where it's obvious
    pub known: bool,
    /// Tooltip of a cross that replaces the length on hover
    pub cross: Option<&'static str>,
    /// Hovered, or its menu is open
    pub lit: bool,
}

/// The heart and the links are handled already.
pub struct RowHits {
    /// The number is a play button on hover
    pub play: bool,
    pub cross: bool,
    /// The three dots
    pub more: Response,
}

impl App {
    pub fn song_row(&mut self, ui: &mut Ui, rect: Rect, id: Id, t: &Track, look: RowLook) -> RowHits {
        hover_fill(ui, rect, id, look.lit, R_CTRL, tone().hover);
        if look.grip && look.lit {
            drag_dots(ui.painter(), pos2(rect.left() + 8.0, rect.center().y), tone().faint);
        }
        let (play, left) = self.row_start(ui, rect, id, t, &look);
        let (cross, more, right) = self.row_end(ui, rect, id, t, &look);
        self.row_text(ui, Rect::from_x_y_ranges(left..=right, rect.y_range()), id, t, &look);
        RowHits { play, cross, more }
    }

    /// Number, heart and cover. Returns whether play was clicked, and where the text starts.
    fn row_start(&mut self, ui: &mut Ui, rect: Rect, id: Id, t: &Track, look: &RowLook) -> (bool, f32) {
        // bars while it plays, play button on hover
        let mut x = rect.left() + 8.0;
        let lead_w = if look.lead.len() > 3 { 48.0 } else { 34.0 };
        let c = pos2(x + lead_w / 2.0, rect.center().y);
        let playing = look.now == Some(true);
        let mut play = false;
        if look.lit && !look.off {
            let area = Rect::from_center_size(c, vec2(lead_w, rect.height()));
            let resp = ui.interact(area, id.with("play"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            play_glyph(ui.painter(), c, 11.0, playing, TEXT);
            describe(&resp, if playing { "Pause" } else { "Play" });
            play = resp.clicked();
        } else if look.now.is_some() {
            playing_bars(ui, c, playing);
        } else {
            ui.painter().text(c, Align2::CENTER_CENTER, &look.lead, digits(13.0), tone().faint);
        }
        x += lead_w;

        // no heart in narrow lists, it's in the menu too
        if rect.width() < 460.0 {
            x += 4.0;
        } else {
            if let Some(on) = look.liked {
                self.heart(ui, pos2(x + 15.0, c.y), &t.id, on, id.with("heart"));
            }
            x += 34.0;
        }
        if look.art {
            let cover = Rect::from_min_size(pos2(x, c.y - 20.0), vec2(40.0, 40.0));
            art(ui, cover, t.image(64).as_deref(), R_ART, ic::NOTE);
            x += 52.0;
        }
        (play, x)
    }

    /// Returns whether the cross was clicked, the dots, and where the text ends.
    fn row_end(&mut self, ui: &mut Ui, rect: Rect, id: Id, t: &Track, look: &RowLook) -> (bool, Response, f32) {
        let (w, cy) = (rect.width(), rect.center().y);
        let end = rect.right() - 16.0;
        let mut cross = false;
        match look.cross.filter(|_| look.lit) {
            Some(tip) => {
                let c = pos2(end - 12.0, cy);
                cross = icon_btn(ui, c, 30.0, (ic::CLOSE, 10.0), false, tip, id.with("cross")).clicked();
            }
            None => {
                let len = model::fmt_ms(t.duration_ms);
                ui.painter().text(pos2(end, cy), Align2::RIGHT_CENTER, len, digits(13.0), tone().dim);
            }
        }
        let c = pos2(end - 64.0, cy);
        let more = more_btn(ui, c, if look.lit { tone().dim } else { tone().faint }, id.with("more"));

        let mut right = c.x - 26.0;
        if let Some((text, to)) = look.side.as_ref().filter(|_| w > 640.0) {
            let side_w = (w * 0.27).min(340.0);
            right -= side_w;
            let g = line_galley(ui, text, body(13.0), tone().dim, side_w - 12.0);
            let at = pos2(right, cy - g.size().y / 2.0);
            self.page_link(ui, at, g, to.clone(), id.with("side"));
            right -= 20.0;
        }
        (cross, more, right)
    }

    fn row_text(&mut self, ui: &mut Ui, rect: Rect, id: Id, t: &Track, look: &RowLook) {
        let tone = tone();
        let (x, cy) = (rect.left(), rect.center().y);
        let (y1, y2) = two_lines(cy, 14.0, 12.5);
        let col = match look.now {
            _ if look.off => tone.faint,
            Some(_) => tone.live,
            None => TEXT,
        };
        // no artist line, so the explicit mark goes behind the title
        let mark_w = if look.known && t.explicit { 21.0 } else { 0.0 };
        let g = line_galley(ui, &t.name, semi(14.0), col, rect.width() - mark_w);
        let size = g.size();
        ui.painter().galley(pos2(x, if look.known { cy - size.y / 2.0 } else { y1 }), g, col);
        let mut left = x;
        if t.explicit {
            let at = if look.known { pos2(x + size.x + 8.0, cy - 6.0) } else { pos2(x, y2 + 1.0) };
            let b = Rect::from_min_size(at, vec2(13.0, 13.0));
            ui.painter().rect_filled(b, 3, tone.lifted);
            ui.painter().text(b.center(), Align2::CENTER_CENTER, "E", semi(9.0), tone.dim);
            left += 18.0;
        }
        if !look.known {
            let color = if look.off { tone.faint } else { tone.dim };
            let names = Names { font: body(12.5), color, max_w: rect.right() - left };
            self.artist_links(ui, pos2(left, y2), &t.artists, names, id);
        }
    }
}

pub fn album_route(t: &Track) -> Option<Route> {
    let album = t.album.as_ref().filter(|a| !a.id.is_empty())?;
    Some(Route::Album(album.id.clone()))
}

/// For `RowLook::side`
pub fn album_of(t: &Track) -> Option<(String, Option<Route>)> {
    Some((t.album.as_ref()?.name.clone(), album_route(t)))
}
