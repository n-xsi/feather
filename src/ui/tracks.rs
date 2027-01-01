use crate::ui::{
    prelude::*,
    reorder::reorder,
    rows::{RowLook, album_of},
};
use std::ops::Range;

#[derive(Clone, Copy, Default)]
pub struct ListOpts<'a> {
    /// Show the album if there's room
    pub album: bool,
    pub art: bool,
    /// Songs can be moved and removed
    pub edit: bool,
    /// Only show this many, but play all of them. 0 shows all.
    pub first: usize,
    /// Whose page it is. Songs only by them don't repeat the name.
    pub by: &'a [model::ArtistRef],
}

#[derive(Clone, Copy)]
pub struct List<'a> {
    pub key: &'a str,
    pub tracks: &'a [Track],
    /// Playlist id, if its songs can be moved and removed
    pub editing: Option<&'a str>,
}

impl App {
    /// Returns where the next button could go.
    pub fn play_buttons(&mut self, ui: &mut Ui, at: Pos2, key: &str, tracks: &[Track]) -> f32 {
        let here = self.is_ctx(key);
        let playing = here && self.pb.playing;
        let r = Rect::from_min_size(at, vec2(112.0, 44.0));
        let label = if playing { "Pause" } else { "Play" };
        let play = button(ui, r, Lead::Play(playing), label, Look::Main, Id::unique(("page-play", key)));
        if play.clicked() && !tracks.is_empty() {
            self.play_or_pause(here, Act::PlayKey(key.to_owned()));
        }
        let c = pos2(r.right() + 32.0, r.center().y);
        self.shuffle_button(ui, c, true, Id::unique(("page-shuffle", key)));
        c.x + 20.0
    }

    /// Returns the hovered one.
    pub fn track_list(&mut self, ui: &mut Ui, key: &str, tracks: &[Track], o: ListOpts) -> Option<usize> {
        let list = List { key, tracks, editing: key.strip_prefix("playlist:").filter(|_| o.edit) };
        let n = if o.first > 0 { o.first.min(tracks.len()) } else { tracks.len() };
        let (origin, w) = (ui.cursor().min, ui.available_width());
        let row = |i: usize| Rect::from_min_size(origin + vec2(0.0, i as f32 * ROW_H), vec2(w, ROW_H));

        // only draw the visible ones
        let clip = ui.clip_rect();
        let first = (((clip.top() - origin.y) / ROW_H).floor().max(0.0) as usize).min(n);
        let last = (((clip.bottom() - origin.y) / ROW_H).ceil().max(0.0) as usize).min(n);
        if o.art {
            fetch_around(ui, &tracks[..n], first..last);
        }
        let (mut under, mut dragged) = (None, None);
        for i in first..last {
            if pointed_at(ui, row(i)) {
                under = Some(i);
            }
            if self.list_row(ui, row(i), list, i, o) {
                dragged = Some(i);
            }
        }
        if let Some(id) = list.editing {
            let rows: Vec<Rect> = (0..n).map(row).collect();
            if let Some((from, to)) = reorder(ui, &rows, dragged, key) {
                self.move_in_playlist(id, tracks, from, to);
            }
        }
        ui.allocate_space(vec2(w, n as f32 * ROW_H));
        under
    }

    /// Returns whether a drag just started.
    fn list_row(&mut self, ui: &mut Ui, rect: Rect, list: List, i: usize, o: ListOpts) -> bool {
        let List { key, tracks, editing } = list;
        let t = &tracks[i];
        let sense = if editing.is_some() { Sense::click_and_drag() } else { Sense::click() };
        let resp = ui.interact(rect, Id::unique(("row", key, i)), sense);
        let now = self.on_now(t);
        let look = RowLook {
            lead: (i + 1).to_string(),
            art: o.art,
            side: if o.album { album_of(t) } else { None },
            liked: self.liked(t, key),
            now,
            off: !t.playable(),
            grip: editing.is_some(),
            known: !o.by.is_empty() && t.artists.iter().all(|a| o.by.iter().any(|b| a.id == b.id)),
            cross: None,
            lit: pointed_at(ui, rect) || menu_open(ui, &resp),
        };
        let hits = self.song_row(ui, rect, resp.id, t, look);
        if hits.play {
            self.play_or_pause(now.is_some(), Act::play(key, tracks, i));
        } else if resp.double_clicked() && t.playable() {
            self.acts.push(Act::play(key, tracks, i));
        }
        row_menu(&resp, &hits.more, |ui| self.track_menu(ui, list, i));
        resp.drag_started_by(egui::PointerButton::Primary)
    }

    pub fn move_in_playlist(&mut self, id: &str, tracks: &[Track], from: usize, to: usize) {
        let uri = tracks[from].uri.clone();
        self.acts.push(Act::EditPlaylist(id.to_owned(), Edit::Move { uri, from, to }));
    }
}

/// Loads covers a few rows ahead.
fn fetch_around(ui: &Ui, tracks: &[Track], shown: Range<usize>) {
    const AHEAD: usize = 14;
    let before = shown.start.saturating_sub(AHEAD)..shown.start;
    let after = shown.end..(shown.end + AHEAD).min(tracks.len());
    for i in before.chain(after) {
        if let Some(url) = tracks[i].image(64) {
            prefetch(ui, &url, 40.0);
        }
    }
}
