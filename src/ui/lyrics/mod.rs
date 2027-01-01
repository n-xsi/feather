//! Synced lyrics, for the lyrics page and full screen. The current line is sharp, and fills in word
//! by word if there are word times. The others are dimmer and more blurred the further away they
//! are.

mod lane;
mod paint;
mod plain;
mod rows;
mod sheet;
mod sweep;

use crate::ui::{bidi, open::open_link, prelude::*, surface::Backdrop};
use plain::plain_sheet;
use sheet::Sheet;

/// How far down the current line is
const PIN: f32 = 0.36;

#[derive(Default)]
pub struct LyricsView {
    pub found: Option<Lyrics>,
    /// URI of the song they were last asked for
    pub asked_for: String,
    /// Better ones for the same song can follow the first.
    serial: u64,
    sheet: Option<Sheet>,
}

impl LyricsView {
    pub fn take_in(&mut self, l: Lyrics) {
        if l.uri == self.asked_for {
            self.found = Some(l);
            self.serial += 1;
        }
    }
}

impl App {
    pub fn want_lyrics(&mut self) {
        if !(self.stage.open || self.nav.route == Route::Lyrics) {
            return;
        }
        let Some(t) = self.pb.track.as_ref().filter(|t| t.uri != self.lyrics.asked_for) else { return };
        self.lyrics.asked_for = t.uri.clone();
        self.lyrics.found = None;
        self.be.send(Cmd::Lyrics(t.clone()));
    }

    pub fn page_lyrics(&mut self, ui: &mut Ui) {
        // the rest of the page, the sheet does its own scrolling
        let h = (ui.clip_rect().bottom() - ui.cursor().top() - 52.0).max(200.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        let size = (r.width() * 0.042).min(h * 0.075).clamp(24.0, 44.0);
        self.lyrics_sheet(ui, r, size, Backdrop::panel(ui.ctx()), true);
        self.lyrics_credit(ui, pos2(r.left(), r.bottom() + 14.0));
    }

    /// `live` lines can be clicked to jump there.
    pub fn lyrics_sheet(&mut self, ui: &mut Ui, area: Rect, size: f32, backdrop: Backdrop, live: bool) {
        // steps of 2, or every letter is rendered again all the time while resizing
        let size = (size / 2.0).round() * 2.0;
        let note = |ui: &Ui, text: &str| {
            let g = wrap_galley(ui, text, heavy(size * 0.8), Color32::from_white_alpha(150), area.width(), 2);
            ui.painter().galley(pos2(area.left(), area.top() + area.height() * PIN), g, TEXT);
        };
        let Some(track) = &self.pb.track else {
            return note(ui, "Play something to see its lyrics.");
        };
        let Some(l) = self.lyrics.found.take_if(|l| l.uri == track.uri) else {
            return note(ui, "Looking for lyrics…");
        };
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(area));
        // room for the blur at the sides
        child.set_clip_rect(area.expand2(vec2(size, 0.0)).intersect(ui.clip_rect()));
        if !l.found {
            note(ui, "No lyrics found for this song.");
        } else if !l.lines.is_empty() {
            self.timed_sheet(&mut child, area, &l.lines, size, backdrop, live);
        } else if l.plain.iter().any(|s| !s.is_empty()) {
            plain_sheet(&mut child, area, &l.plain, size, &track.uri);
        } else {
            note(ui, "♪  Instrumental");
        }
        self.lyrics.found = Some(l);
    }

    /// Returns whether a link is hovered.
    pub fn lyrics_credit(&self, ui: &mut Ui, at: Pos2) -> bool {
        let uri = self.pb.track.as_ref().map(|t| &t.uri);
        let Some(l) = self.lyrics.found.as_ref().filter(|l| l.found && Some(&l.uri) == uri) else { return false };
        let words = Color32::from_white_alpha(110);
        let lay_out = |ui: &Ui, s: &str, col| ui.painter().layout_job(bidi::job(s, body(12.0), col));
        let (mut x, mut over) = (at.x, false);
        for (i, (name, link)) in l.credit.iter().enumerate() {
            let before = if i == 0 { "Lyrics from " } else { ", " };
            let g = lay_out(ui, before, words);
            let w = g.size().x;
            ui.painter().galley(pos2(x, at.y), g, words);
            let g = lay_out(ui, name, TEXT);
            let r = Rect::from_min_size(pos2(x + w, at.y), g.size());
            x = r.right();
            let resp = ui
                .interact(r.expand(3.0), Id::unique(("lyrics-credit", i)), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            let col = if resp.hovered() { TEXT } else { Color32::from_white_alpha(160) };
            ui.painter().galley_with_override_text_color(r.min, g, col);
            if resp.hovered() {
                over = true;
                ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, col));
            }
            if resp.clicked() && link.starts_with("https://") {
                open_link(ui, link);
            }
        }
        over
    }
}

/// Aligns the whole song to the right.
fn mostly_rtl<'a>(lines: impl ExactSizeIterator<Item = &'a str>) -> bool {
    let all = lines.len();
    lines.filter(|l| bidi::is_rtl(l)).count() * 2 > all
}
