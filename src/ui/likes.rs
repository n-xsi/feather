use crate::{spotify::CHECK_MAX, ui::prelude::*};

/// By song id, as far as we know
#[derive(Default)]
pub struct Likes {
    /// Liked or not, and as of when
    known: HashMap<String, (bool, Instant)>,
    /// Drawn this frame and not in `known`
    unknown: Vec<String>,
    /// When we last asked
    asked: HashMap<String, Instant>,
}

impl Likes {
    fn get(&self, id: &str) -> Option<bool> {
        self.known.get(id).map(|(on, _)| *on)
    }

    /// Newer knowledge stays. An old answer can come in after a click on the heart.
    pub fn learn(&mut self, id: String, on: bool, at: Instant) {
        let known = self.known.entry(id).or_insert((on, at));
        if at >= known.1 {
            *known = (on, at);
        }
    }
}

impl App {
    /// None if it can't be liked. `key` is the list it's in.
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

    /// Shown right away. The backend undoes it if Spotify refuses.
    pub fn like(&mut self, id: &str, on: bool) {
        self.likes.learn(id.to_owned(), on, Instant::now());
        self.cmd(Cmd::SetSaved(id.to_owned(), on));
    }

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

    /// Waits until the page stands still.
    pub fn ask_liked(&mut self, scrolling: bool) {
        let mut ids = std::mem::take(&mut self.likes.unknown);
        if scrolling || ids.is_empty() {
            return;
        }
        ids.retain(|id| {
            // again after a minute, in case the answer never came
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
    fn late_answer() {
        let mut likes = Likes::default();
        assert_eq!(likes.get("a"), None);
        let asked = Instant::now();
        let clicked = asked + Duration::from_millis(5);
        likes.learn("a".into(), true, clicked);
        likes.learn("a".into(), false, asked);
        assert_eq!(likes.get("a"), Some(true));
        // a later answer counts, and so does undoing a like that failed
        likes.learn("a".into(), false, clicked + Duration::from_secs(1));
        assert_eq!(likes.get("a"), Some(false));
    }
}
