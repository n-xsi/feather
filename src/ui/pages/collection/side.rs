//! What a playlist, album or Liked Songs page is: its cover, its title with what's said under it,
//! and its buttons.

use super::info::Info;
use crate::{
    model::ArtistRef,
    ui::{links::Names, prelude::*},
};

/// Height of the line that says who it's by.
const BY_H: f32 = 23.0;
/// Space between the words and what's above and below them.
const GAP_ABOVE: f32 = 18.0;
const BUTTONS_H: f32 = 44.0;

impl App {
    /// The left side of the page, inside `r`: it stays below the page's top row until the songs
    /// end. Returns how high it is.
    pub(super) fn collection_side(&mut self, ui: &mut Ui, r: Rect, key: &str, c: &Collection, info: &Info) -> f32 {
        let w = r.width();
        let view = ui.clip_rect();
        let (stay, bottom) = (view.top() + TOP_H + 6.0, view.bottom() - 26.0);
        let mut words = Words::new(ui, c, info, w, 3);
        words.gap = 8.0;
        if !c.description.is_empty() {
            words.about = Some(wrap_galley(ui, &c.description, body(13.5), tone().dim, w, 4));
        }
        // The cover takes what a short window leaves.
        let text = words.height();
        let room = bottom - stay - text - GAP_ABOVE - 20.0 - BUTTONS_H;
        let d = w.min(room).max(120.0).floor();
        let h = d + GAP_ABOVE + text + 20.0 + BUTTONS_H;
        // (Too tall for the window, it scrolls until its end shows, and stays there.)
        let pin = stay.min(bottom - h);
        let at = pos2(r.left(), pin.min(r.bottom() - h).max(r.top()));
        if at.y == stay {
            self.page.still = r.right() + 34.0;
        }
        self.sleeve(ui, Rect::from_min_size(at, vec2(d, d)), key, c);
        let end = self.collection_words(ui, at + vec2(0.0, d + GAP_ABOVE), words, key);
        self.collection_buttons(ui, pos2(at.x, end + 20.0), key, c);
        h
    }

    /// The same above the songs, for narrow pages.
    pub(super) fn collection_top(&mut self, ui: &mut Ui, key: &str, c: &Collection, info: &Info) {
        let w = ui.available_width();
        let at = ui.cursor().min;
        let d = (w * 0.3).clamp(96.0, 168.0).floor();
        let words = Words::new(ui, c, info, w - d - 22.0, 2);
        let text = words.height();
        let h = d.max(text + GAP_ABOVE + BUTTONS_H);
        self.sleeve(ui, Rect::from_min_size(at, vec2(d, d)), key, c);
        let start = pos2(at.x + d + 22.0, at.y + (h - text - 62.0) / 2.0);
        let end = self.collection_words(ui, start, words, key);
        self.collection_buttons(ui, pos2(start.x, end + GAP_ABOVE), key, c);
        ui.allocate_space(vec2(w, h));
        if !c.description.is_empty() {
            ui.add_space(14.0);
            ui.label(wrap_galley(ui, &c.description, body(13.5), tone().dim, w, 12));
        }
    }

    /// Paints the words from `at` down. Returns where they end.
    fn collection_words(&mut self, ui: &mut Ui, mut at: Pos2, words: Words, key: &str) -> f32 {
        let paint = |ui: &Ui, at: Pos2, g: Arc<Galley>| {
            let h = g.size().y;
            ui.painter().galley(at, g, TEXT);
            h
        };
        at.y += paint(ui, at - vec2(1.0, 0.0), words.title) + words.gap;
        if !words.by.is_empty() {
            let names = Names { font: semi(14.5), color: TEXT, max_w: words.w };
            self.artist_links(ui, at, words.by, names, Id::unique(("by", key)));
            at.y += BY_H;
        }
        at.y += paint(ui, at, words.facts);
        if let Some(about) = words.about {
            at.y += 12.0 + paint(ui, at + vec2(0.0, 12.0), about);
        }
        at.y
    }

    fn collection_buttons(&mut self, ui: &mut Ui, at: Pos2, key: &str, c: &Collection) {
        let none = c.tracks.is_empty() && c.complete;
        let x = if none { at.x - 4.0 } else { self.play_buttons(ui, at, key, &c.tracks) };
        let more = more_btn(ui, pos2(x + 18.0, at.y + 22.0), tone().dim, Id::unique(("page-more", key)));
        egui::Popup::menu(&more).show(|ui| self.place_menu(ui, key));
    }

    /// The cover. While its songs play, the record is halfway out of it.
    fn sleeve(&mut self, ui: &mut Ui, r: Rect, key: &str, c: &Collection) {
        let playing = self.is_ctx(key) && self.pb.playing;
        let out = smooth(ui.ctx().animate_bool_with_time(Id::unique(("record", key)), playing, 0.45));
        if out > 0.0 {
            let x = r.right() - r.width() * 0.47 + (r.width() * 0.12).min(26.0) * out;
            record(ui.painter(), pos2(x, r.center().y), r.width() * 0.47);
        }
        if c.kind == Some(Kind::Liked) {
            liked_art(ui.painter(), r, R_CARD);
        } else {
            let glyph = if c.kind == Some(Kind::Album) { ic::ALBUM } else { ic::LIST };
            art(ui, r, c.image.as_deref(), R_CARD, glyph);
        }
    }
}

/// The title and what's said under it, laid out to fit in a width.
struct Words<'a> {
    w: f32,
    title: Arc<Galley>,
    /// Space under the title.
    gap: f32,
    by: &'a [ArtistRef],
    facts: Arc<Galley>,
    /// Its description, if it's told here.
    about: Option<Arc<Galley>>,
}

impl<'a> Words<'a> {
    /// `rows` is how many lines the title can take. Long ones are set a little smaller.
    fn new(ui: &Ui, c: &Collection, info: &'a Info, w: f32, rows: usize) -> Self {
        let size = if text_width(ui, &c.title, heavy(30.0)) <= w * 1.6 { 30.0 } else { 24.0 };
        let title = wrap_galley(ui, &c.title, heavy(size), TEXT, w, rows);
        let facts = wrap_galley(ui, &info.facts, body(13.5), tone().dim, w, 3);
        Words { w, title, gap: 6.0, by: &info.by, facts, about: None }
    }

    fn height(&self) -> f32 {
        let by = if self.by.is_empty() { 0.0 } else { BY_H };
        let about = self.about.as_ref().map_or(0.0, |g| 12.0 + g.size().y);
        self.title.size().y + self.gap + by + self.facts.size().y + about
    }
}

/// A record, as it looks from above.
fn record(p: &Painter, c: Pos2, r: f32) {
    let t = tone();
    p.circle_filled(c, r, lerp_color(t.frame[1], Color32::BLACK, 0.25));
    for k in 0..6 {
        p.circle_stroke(c, r * (0.95 - k as f32 * 0.075), Stroke::new(1.0, t.raised.gamma_multiply(0.8)));
    }
    p.circle_filled(c, r * 0.36, t.live);
}
