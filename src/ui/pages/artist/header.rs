use super::ArtistTab;
use crate::ui::{pages::hero::Hero, prelude::*};

impl App {
    pub(super) fn artist_header(&mut self, ui: &mut Ui, a: &ArtistPage, key: &str) {
        let photo = model::pick_image(&a.artist.images, 640);
        let (name, banner) = (a.artist.name.as_str(), a.extra.banner.as_deref());
        let hero = Hero { name, photo: photo.as_deref(), banner, facts: facts_of(a), initial: false, buttons: true };
        let buttons = self.hero(ui, hero);
        self.artist_buttons(ui, buttons.min, buttons.right(), a, key);
    }

    fn artist_buttons(&mut self, ui: &mut Ui, at: Pos2, right: f32, a: &ArtistPage, key: &str) {
        let label = "All songs";
        let x = self.play_buttons(ui, at, key, &a.top) + 10.0;
        let r = Rect::from_min_size(pos2(x, at.y), vec2(button_w(ui, Lead::Nothing, label) + 8.0, 44.0));
        // if not, there's a tab for it right below
        let fits = r.right() <= right;
        if fits && button(ui, r, Lead::Nothing, label, Look::Soft, Id::unique(("artist-all", key))).clicked() {
            self.artists.view.go_to(ArtistTab::Songs, None);
        }
    }
}

/// Listeners and followers, else genres and the number of releases
fn facts_of(a: &ArtistPage) -> Vec<String> {
    let known = [(a.extra.monthly_listeners, "monthly listeners"), (a.extra.followers, "followers")];
    let mut out: Vec<String> =
        known.into_iter().filter(|(n, _)| *n > 0).map(|(n, what)| format!("{} {what}", thousands(n))).collect();
    if !out.is_empty() {
        return out;
    }
    out.extend(a.artist.genres.iter().take(2).map(|g| model::capitalize(g)));
    for (group, one, many) in [("album", "album", "albums"), ("single", "single or EP", "singles and EPs")] {
        let n = a.albums.iter().filter(|al| al.album_group == group).count();
        if n > 0 {
            out.push(format!("{n} {}", if n == 1 { one } else { many }));
        }
    }
    out
}

/// 1234567 -> "1,234,567"
fn thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn thousands() {
        for (n, s) in [(7, "7"), (999, "999"), (1000, "1,000"), (1_234_567, "1,234,567")] {
            assert_eq!(super::thousands(n), s);
        }
    }
}
