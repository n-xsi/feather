//! Lyrics: big lines that follow the song, on a page of their own and in the full-screen player.
//!
//! The line being sung is sharp and bright, and fills in word by word when the lyrics have times
//! for words; the others dim and blur with their distance from it.

mod lane;
mod paint;
mod plain;
mod rows;
mod sheet;
mod sweep;

use crate::ui::{bidi, open::open_link, prelude::*, stage::Backdrop};
use plain::plain_sheet;
use sheet::Sheet;

/// Where the current line sits, from the top of the sheet.
const PIN: f32 = 0.36;

/// The current song's lyrics, and how far they've been looked up.
#[derive(Default)]
pub struct LyricsView {
    pub found: Option<Lyrics>,
    /// The song (its URI) they were last asked for.
    pub asked_for: String,
    /// Counts the lyrics received: better ones for the same song can follow the first.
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
    /// Ask for the current song's lyrics while they're on screen.
    pub fn want_lyrics(&mut self) {
        if !(self.stage.open || self.nav.route == Route::Lyrics) {
            return;
        }
        let Some(t) = self.pb.track.as_ref().filter(|t| t.uri != self.lyrics.asked_for) else { return };
        self.lyrics.asked_for = t.uri.clone();
        self.lyrics.found = None;
        self.be.send(Cmd::Lyrics(t.clone()));
    }

    /// Just the lyrics: which song they belong to is in the player bar.
    pub fn page_lyrics(&mut self, ui: &mut Ui) {
        // The rest of the page, exactly: the sheet scrolls itself.
        let h = (ui.clip_rect().bottom() - ui.cursor().top() - 52.0).max(200.0);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
        // Larger in larger windows.
        let size = (r.width() * 0.042).min(h * 0.075).clamp(24.0, 44.0);
        self.lyrics_sheet(ui, r, size, Backdrop::Flat(tone().page), true);
        self.lyrics_credit(ui, pos2(r.left(), r.bottom() + 14.0));
    }

    /// The current song's lyrics in `area`, following along. Lines can be clicked to jump there
    /// unless `live` is false.
    pub fn lyrics_sheet(&mut self, ui: &mut Ui, area: Rect, size: f32, backdrop: Backdrop, live: bool) {
        // In even steps, so letters aren't redrawn all the time while the window is resized.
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
        // Room at the sides for the blur to spill over.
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

    /// Where the lyrics are from, as small links starting at `at`. Returns whether the pointer is
    /// on one.
    pub fn lyrics_credit(&self, ui: &mut Ui, at: Pos2) -> bool {
        let uri = self.pb.track.as_ref().map(|t| &t.uri);
        let Some(l) = self.lyrics.found.as_ref().filter(|l| l.found && Some(&l.uri) == uri) else { return false };
        let words = Color32::from_white_alpha(110);
        let lay_out = |ui: &Ui, s: &str, col| ui.painter().layout_job(bidi::job(s, body(12.0), col));
        let (mut x, mut over) = (at.x, false);
        for (i, (name, link)) in l.credit.iter().enumerate() {
            let before = match i {
                0 => "Lyrics from ",
                _ if tone().stage => "  ·  ",
                _ => ", ",
            };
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

/// Songs mostly in a right-to-left script align to the right.
fn mostly_rtl<'a>(lines: impl ExactSizeIterator<Item = &'a str>) -> bool {
    let all = lines.len();
    lines.filter(|l| bidi::is_rtl(l)).count() * 2 > all
}
