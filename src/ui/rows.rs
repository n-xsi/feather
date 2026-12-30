//! One row of a song list, as every list on the pages draws it.

use crate::ui::*;

pub(crate) const ROW_H: f32 = 56.0;

/// What a song's row shows besides its title, artists and length.
#[derive(Default)]
pub(crate) struct RowLook {
    /// What's before the heart: its number, or when it was played.
    pub(crate) lead: String,
    /// Its cover. (Lists from one album leave it out.)
    pub(crate) art: bool,
    /// In a column of its own where there's room, and where that leads.
    pub(crate) side: Option<(String, Option<Route>)>,
    /// Whether it's liked; none for what can't be (files, episodes), which gets no heart.
    pub(crate) liked: Option<bool>,
    /// The song on now, and whether it's playing.
    pub(crate) now: Option<bool>,
    /// It can't be played.
    pub(crate) off: bool,
    /// It can be dragged to another place.
    pub(crate) grip: bool,
    /// It's plain who it's by, so that isn't said again.
    pub(crate) known: bool,
    /// Under the pointer, a cross in place of its length, and what that does.
    pub(crate) cross: Option<&'static str>,
    /// The pointer is on the row, or its menu is open.
    pub(crate) lit: bool,
}

/// What was clicked on a row. (Its heart and links take care of themselves.)
pub(crate) struct RowHits {
    /// The number, which turns into a play button under the pointer.
    pub(crate) play: bool,
    pub(crate) cross: bool,
    /// The three dots.
    pub(crate) more: Response,
}

/// Which songs (by id) are in Liked Songs, as far as that's known, and as of when.
#[derive(Default)]
pub(crate) struct Likes(HashMap<String, (bool, Instant)>);

impl Likes {
    fn get(&self, id: &str) -> Option<bool> {
        self.0.get(id).map(|(on, _)| *on)
    }

    /// Learn that a song was liked, or wasn't, at `at`. What's known from later stays: an answer
    /// can still be on its way when the user clicks the heart.
    pub(crate) fn learn(&mut self, id: String, on: bool, at: Instant) {
        let known = self.0.entry(id).or_insert((on, at));
        if at >= known.1 {
            *known = (on, at);
        }
    }

    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
}

impl App {
    /// Whether a song is in Liked Songs, as far as that's known; none if it can't be. `key` is the
    /// list it's in.
    pub(crate) fn liked(&mut self, t: &Track, key: &str) -> Option<bool> {
        if t.id.is_empty() || !matches!(t.kind.as_str(), "" | "track") {
            return None;
        }
        let known = self.saved.get(&t.id);
        if known.is_none() && key != "liked" {
            self.unknown.push(t.id.clone());
        }
        Some(known.unwrap_or(key == "liked"))
    }

    /// Add a song to Liked Songs, or remove it. Shown right away; the backend takes it back if
    /// Spotify refuses.
    pub(crate) fn like(&mut self, id: &str, on: bool) {
        self.saved.learn(id.to_owned(), on, Instant::now());
        self.acts.push(Act::Cmd(Cmd::SetSaved(id.to_owned(), on)));
    }

    /// The heart of song `id`.
    pub(crate) fn heart(&mut self, ui: &mut Ui, c: Pos2, song: &str, on: bool, id: Id) {
        let resp = ui.interact(Rect::from_center_size(c, vec2(30.0, 32.0)), id, Sense::click());
        let t = hover_t(ui, id, resp.hovered());
        let (glyph, tip) =
            if on { (ic::HEART_FILL, "Remove from Liked Songs") } else { (ic::HEART, "Add to Liked Songs") };
        let col = lerp_color(if on { tone().live } else { tone().faint }, TEXT, t);
        ui.painter().text(c, Align2::CENTER_CENTER, glyph, icon(14.0), col);
        describe(&resp, tip);
        if resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(tip).clicked() {
            self.like(song, !on);
        }
    }

    /// Draw a song's row in `rect`.
    pub(crate) fn song_row(&mut self, ui: &mut Ui, rect: Rect, id: Id, t: &Track, look: RowLook) -> RowHits {
        let tone = tone();
        let w = rect.width();
        let cy = rect.center().y;
        let narrow = w < 460.0;
        hover_fill(ui, rect, id, look.lit, R_CTRL, tone.hover);
        if look.grip && look.lit {
            drag_dots(ui.painter(), pos2(rect.left() + 8.0, cy), tone.faint);
        }

        // The number: bars while the song plays, and a play button under the pointer.
        let mut x = rect.left() + 8.0;
        let lead_w = if look.lead.len() > 3 { 48.0 } else { 34.0 };
        let c = pos2(x + lead_w / 2.0, cy);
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
            ui.painter().text(c, Align2::CENTER_CENTER, &look.lead, digits(13.0), tone.faint);
        }
        x += lead_w;

        // Its heart, unless a narrow list needs the room (the menu has it too).
        if !narrow {
            if let Some(on) = look.liked {
                self.heart(ui, pos2(x + 15.0, cy), &t.id, on, id.with("heart"));
            }
            x += 34.0;
        } else {
            x += 4.0;
        }
        if look.art {
            let a = Rect::from_min_size(pos2(x, cy - 20.0), vec2(40.0, 40.0));
            art(ui, a, t.image(64).as_deref(), R_ART, ic::NOTE);
            x += 52.0;
        }

        let end = rect.right() - 16.0;
        let mut cross = false;
        match look.cross.filter(|_| look.lit) {
            Some(tip) => {
                let c = pos2(end - 12.0, cy);
                cross = icon_btn(ui, c, 30.0, ic::CLOSE, 10.0, false, tip, id.with("cross")).clicked();
            }
            None => {
                let len = model::fmt_ms(t.duration_ms);
                ui.painter().text(pos2(end, cy), Align2::RIGHT_CENTER, len, digits(13.0), tone.dim);
            }
        }
        let more_c = pos2(end - 64.0, cy);
        let more = more_btn(ui, more_c, if look.lit { tone.dim } else { tone.faint }, id.with("more"));

        let mut right = more_c.x - 26.0;
        if let Some((text, to)) = look.side.filter(|_| w > 640.0) {
            let side_w = (w * 0.27).min(340.0);
            right -= side_w;
            self.side_link(ui, pos2(right, cy), side_w - 12.0, &text, to, id.with("side"));
            right -= 20.0;
        }

        let tw = right - x;
        let (y1, y2) = two_lines(cy, 14.0, 12.5);
        let col = if look.off {
            tone.faint
        } else if look.now.is_some() {
            tone.live
        } else {
            TEXT
        };
        let g = line_galley(ui, &t.name, semi(14.0), col, tw - if look.known && t.explicit { 21.0 } else { 0.0 });
        let size = g.size();
        ui.painter().galley(pos2(x, if look.known { cy - size.y / 2.0 } else { y1 }), g, col);
        let mut ax = x;
        if t.explicit {
            let at = if look.known { pos2(x + size.x + 8.0, cy - 6.0) } else { pos2(x, y2 + 1.0) };
            let b = Rect::from_min_size(at, vec2(13.0, 13.0));
            ui.painter().rect_filled(b, 3, tone.lifted);
            ui.painter().text(b.center(), Align2::CENTER_CENTER, "E", semi(9.0), tone.dim);
            ax += 18.0;
        }
        let col = if look.off { tone.faint } else { tone.dim };
        if !look.known {
            self.artist_links(ui, &t.artists, pos2(ax, y2), x + tw - ax, body(12.5), col, id);
        }
        RowHits { play, cross, more }
    }

    /// The album a song is from, or the list it was played from.
    fn side_link(&mut self, ui: &mut Ui, at: Pos2, w: f32, text: &str, to: Option<Route>, id: Id) {
        let g = line_galley(ui, text, body(13.0), tone().dim, w);
        let r = Rect::from_min_size(pos2(at.x, at.y - g.size().y / 2.0), g.size());
        let Some(to) = to else {
            ui.painter().galley(r.min, g, TEXT);
            return;
        };
        let resp = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let g = if resp.hovered() { line_galley(ui, text, body(13.0), TEXT, w) } else { g };
        ui.painter().galley(r.min, g, TEXT);
        if resp.hovered() {
            ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, TEXT));
        }
        if resp.clicked() {
            self.acts.push(Act::Go(to));
        }
    }

    /// Comma-separated, individually clickable artist names, elided to `max_w`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn artist_links(
        &mut self,
        ui: &mut Ui,
        artists: &[model::ArtistRef],
        pos: Pos2,
        max_w: f32,
        font: FontId,
        col: Color32,
        id: Id,
    ) {
        let mut x = pos.x;
        let right = pos.x + max_w;
        for (j, a) in artists.iter().enumerate() {
            if x >= right - 8.0 {
                break;
            }
            let g = line_galley(ui, &a.name, font.clone(), col, right - x);
            let r = Rect::from_min_size(pos2(x, pos.y), g.size());
            x += g.size().x;
            if a.id.is_empty() {
                ui.painter().galley(r.min, g, col);
            } else {
                let resp = ui.interact(r, id.with(("artist", j)), Sense::click());
                if resp.hovered() {
                    let g = line_galley(ui, &a.name, font.clone(), TEXT, right - r.left());
                    ui.painter().galley(r.min, g, TEXT);
                    ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, TEXT));
                } else {
                    ui.painter().galley(r.min, g, col);
                }
                if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                    self.acts.push(Act::Go(Route::Artist(a.id.clone())));
                }
            }
            if j + 1 < artists.len() {
                let sep = ui.painter().layout_no_wrap(", ".into(), font.clone(), col);
                let sw = sep.size().x;
                ui.painter().galley(pos2(x, pos.y), sep, col);
                x += sw;
            }
        }
    }

    /// "Go to artist" and "Go to album" menu entries.
    pub(crate) fn go_menu_items(&mut self, ui: &mut Ui, t: &Track) {
        if let Some(a) = t.artists.first().filter(|a| !a.id.is_empty()) {
            if menu_item(ui, ic::PERSON, "Go to artist").clicked() {
                self.acts.push(Act::Go(Route::Artist(a.id.clone())));
                ui.close();
            }
        }
        if let Some(al) = t.album.as_ref().filter(|a| !a.id.is_empty()) {
            if menu_item(ui, ic::ALBUM, "Go to album").clicked() {
                self.acts.push(Act::Go(Route::Album(al.id.clone())));
                ui.close();
            }
        }
    }

    /// Menu entry that adds a song to Liked Songs or removes it.
    pub(crate) fn like_menu_item(&mut self, ui: &mut Ui, t: &Track, key: &str) {
        let Some(on) = self.liked(t, key) else { return };
        let (g, l) = if on { (ic::HEART_FILL, "Remove from Liked Songs") } else { (ic::HEART, "Add to Liked Songs") };
        if menu_item(ui, g, l).clicked() {
            self.like(&t.id, !on);
            ui.close();
        }
    }
}

/// The song's album as a row's side text.
pub(crate) fn album_of(t: &Track) -> Option<(String, Option<Route>)> {
    let al = t.album.as_ref()?;
    Some((al.name.clone(), (!al.id.is_empty()).then(|| Route::Album(al.id.clone()))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_late_answer_does_not_undo_a_click() {
        let mut likes = Likes::default();
        assert_eq!(likes.get("a"), None);
        let asked = Instant::now();
        let clicked = asked + Duration::from_millis(5);
        likes.learn("a".into(), true, clicked);
        likes.learn("a".into(), false, asked);
        assert_eq!(likes.get("a"), Some(true));
        // One that was asked for afterwards counts, and so does taking back a like that failed.
        likes.learn("a".into(), false, clicked + Duration::from_secs(1));
        assert_eq!(likes.get("a"), Some(false));
    }
}
