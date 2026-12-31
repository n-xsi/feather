//! Liked Songs: which songs are in it, and the heart that changes that.

use crate::{spotify::CHECK_MAX, ui::prelude::*};

/// Which songs (by id) are in Liked Songs, as far as that's known.
#[derive(Default)]
pub struct Likes {
    /// Whether each is liked, and as of when.
    known: HashMap<String, (bool, Instant)>,
    /// Songs drawn this frame that aren't in `known`.
    unknown: Vec<String>,
    /// When each of those was last asked about.
    asked: HashMap<String, Instant>,
}

impl Likes {
    fn get(&self, id: &str) -> Option<bool> {
        self.known.get(id).map(|(on, _)| *on)
    }

    /// Learn that a song was liked, or wasn't, at `at`. What's known from later stays: an answer
    /// can still be on its way when the user clicks the heart.
    pub fn learn(&mut self, id: String, on: bool, at: Instant) {
        let known = self.known.entry(id).or_insert((on, at));
        if at >= known.1 {
            *known = (on, at);
        }
    }
}

impl App {
    /// Whether a song is in Liked Songs, as far as that's known; none if it can't be. `key` is the
    /// list it's in.
    pub fn liked(&mut self, t: &Track, key: &str) -> Option<bool> {
        if t.id.is_empty() || !matches!(t.kind.as_str(), "" | "track") {
            return None;
        }
        let known = self.likes.get(&t.id);
        if known.is_none() && key != "liked" {
            self.likes.unknown.push(t.id.clone());
        }
        Some(known.unwrap_or(key == "liked"))
    }

    /// Add a song to Liked Songs, or remove it. Shown right away; the backend takes it back if
    /// Spotify refuses.
    pub fn like(&mut self, id: &str, on: bool) {
        self.likes.learn(id.to_owned(), on, Instant::now());
        self.cmd(Cmd::SetSaved(id.to_owned(), on));
    }

    /// The heart of song `id`.
    pub fn heart(&mut self, ui: &mut Ui, c: Pos2, song: &str, on: bool, id: Id) {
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

    /// Ask which of the songs just drawn are liked, once the page stands still.
    pub fn ask_liked(&mut self, scrolling: bool) {
        let mut ids = std::mem::take(&mut self.likes.unknown);
        if scrolling || ids.is_empty() {
            return;
        }
        ids.retain(|id| {
            // Asked again after a while, in case the answer never came.
            let due = self.likes.asked.get(id).is_none_or(|t| t.elapsed() > Duration::from_secs(60));
            if due {
                self.likes.asked.insert(id.clone(), Instant::now());
            }
            due
        });
        for ids in ids.chunks(CHECK_MAX) {
            self.be.send(Cmd::CheckSaved(ids.to_vec()));
        }
    }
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
