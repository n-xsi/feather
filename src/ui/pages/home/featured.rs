//! The songs at the top of Home, beside one big cover: that of the song under the pointer, else of
//! the one playing.

use crate::ui::{
    cards::{cover_play, shade_cover},
    prelude::*,
    rows::album_route,
};

/// Space between the big cover and its songs.
pub const GUTTER: f32 = 28.0;
/// The least width for songs beside the big cover.
const BESIDE: f32 = 310.0;

/// How many songs the big cover on a page `w` wide has beside it, how big that makes it, and
/// whether the page has room for both.
pub fn featured_size(w: f32) -> (usize, f32, bool) {
    let rows = if w >= 1400.0 {
        7
    } else if w >= 1100.0 {
        6
    } else {
        5
    };
    let d = rows as f32 * ROW_H;
    (rows, d, w - d - GUTTER >= BESIDE)
}

impl App {
    pub(super) fn featured(&mut self, ui: &mut Ui, title: &str, key: &str, songs: &[Track]) {
        let all = Id::unique(("featured-all", key));
        let open = ui.data(|d| d.get_temp::<bool>(all)).unwrap_or(false);
        let w = ui.available_width();
        let (rows, d, beside) = featured_size(w);
        let more = (songs.len() > rows).then_some(if open { "Show less" } else { "Show all" });
        if section_head(ui, title, more) {
            ui.data_mut(|d| d.insert_temp(all, !open));
        }
        let first = if open { songs.len() } else { songs.len().min(rows) };
        if !beside || songs.len() < rows {
            self.track_list(ui, key, songs, ListOpts { art: true, first, ..Default::default() });
            return;
        }
        let cover = Rect::from_min_size(ui.cursor().min, vec2(d, d));
        let list = Rect::from_min_size(pos2(cover.right() + GUTTER, cover.top()), vec2(w - d - GUTTER, d));
        let over = inside(ui, list, |ui| {
            self.track_list(ui, key, songs, ListOpts { album: true, first, ..Default::default() })
        });

        let id = Id::unique(("featured-cover", key));
        let near = ui.rect_contains_pointer(cover.with_max_x(list.left()));
        let i = self.featured_song(ui, id, over, near, &songs[..first]).min(songs.len() - 1);
        let px = (d * ui.pixels_per_point()) as u32;
        for url in songs[..first.min(rows)].iter().filter_map(|t| t.image(px)) {
            prefetch(ui, &url, d);
        }
        art_dissolve(ui, cover, songs[i].image(px).as_deref(), R_CARD, ic::NOTE, id);
        self.featured_cover(ui, cover, id, key, songs, i);
        // As much as there is under a card's text, so that all sections look equally far apart.
        ui.add_space(6.0);
    }

    /// Which song the big cover shows: the one under the pointer (`over`), else the one that's on.
    /// Moving on to the cover, across the gap (`near`), keeps the song there to be clicked.
    fn featured_song(&self, ui: &Ui, id: Id, over: Option<usize>, near: bool, songs: &[Track]) -> usize {
        let last = id.with("last");
        let picked = over.or_else(|| ui.data(|d| d.get_temp::<usize>(last)).filter(|_| near));
        ui.data_mut(|d| {
            if let Some(i) = picked {
                d.insert_temp(last, i);
            } else {
                d.remove::<usize>(last);
            }
        });
        picked.or_else(|| songs.iter().position(|t| self.on_now(t).is_some())).unwrap_or(0)
    }

    /// The big cover opens song `i`'s album; its button plays the song, and what follows it here.
    fn featured_cover(&mut self, ui: &mut Ui, cover: Rect, id: Id, key: &str, songs: &[Track], i: usize) {
        let t = &songs[i];
        let resp = ui.interact(cover, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        describe(&resp, t.album_name());
        let lit = hover_t(ui, id, pointed_at(ui, cover));
        shade_cover(ui, cover, R_CARD, lit);
        let now = self.on_now(t);
        let c = cover.right_bottom() - vec2(38.0, 38.0);
        if cover_play(ui, c, 48.0, now == Some(true), lit, id.with("play")) {
            self.play_or_pause(now.is_some(), Act::play(key, songs, i));
        } else if resp.clicked() {
            self.acts.extend(album_route(t).map(Act::Go));
        }
    }
}
