//! The top of the artist page: their portrait, name, numbers and buttons, over their banner.

use super::{ArtistTab, portrait_size};
use crate::ui::prelude::*;

impl App {
    /// The banner goes across the top of the page, out to its edges, and melts into it behind the
    /// artist's portrait, name and buttons.
    pub(super) fn artist_header(&mut self, ui: &mut Ui, a: &ArtistPage, key: &str) {
        let w = ui.available_width();
        let (d, gap) = portrait_size(w);
        let text_w = w - d - gap;
        let name = &a.artist.name;
        let facts = Facts::new(ui, facts_of(a), text_w);
        let size = fit_title(ui, name, text_w, 64.0);
        let title_h = line_galley(ui, name, heavy(size), TEXT, text_w).size().y;
        let block = title_h + 6.0 + facts.h + 20.0 + 44.0;

        // Most of the banner shows above the portrait; the page's top row lies over it.
        let above = if a.extra.banner.is_some() { (d * 0.85 - 50.0).max(36.0) } else { 14.0 };
        let hero_h = block.max(d);
        let (rect, _) = ui.allocate_exact_size(vec2(w, above + hero_h + 4.0), Sense::hover());
        let hero = Rect::from_min_size(pos2(rect.left(), rect.top() + above), vec2(w, hero_h));
        let photo = model::pick_image(&a.artist.images, 640);
        self.artist_back(ui, rect.top(), hero, a.extra.banner.as_deref(), photo.as_deref());

        let portrait = Rect::from_min_size(pos2(hero.left(), hero.center().y - d / 2.0), vec2(d, d));
        let round = (d / 2.0) as u8;
        let dark = Color32::from_black_alpha(110);
        let shadow = egui::epaint::Shadow { offset: [0, 8], blur: 32, spread: 0, color: dark };
        ui.painter().add(shadow.as_shape(portrait, round));
        art(ui, portrait, photo.as_deref(), round, ic::PERSON);

        let mut at = pos2(portrait.right() + gap, hero.center().y - block / 2.0);
        title(ui, at, name, size, text_w);
        at.y += title_h + 6.0;
        facts.paint(ui, at);
        at.y += facts.h + 20.0;
        self.artist_buttons(ui, at, hero.right(), a, key);
    }

    /// What's behind the hero, from the top of the page to a little below it.
    fn artist_back(&mut self, ui: &Ui, top: f32, hero: Rect, banner: Option<&str>, photo: Option<&str>) {
        let page = ui.clip_rect();
        let below = if banner.is_some() { 48.0 } else { 90.0 };
        let back = Rect::from_min_max(pos2(page.left(), top - TOP_H - 6.0), pos2(page.right(), hero.bottom() + below));
        // The page's top row gets its background as the name reaches it.
        self.page.clear_top = (hero.top() - back.top() - TOP_H).max(1.0);
        if ui.is_rect_visible(back) {
            let t = (hero.top() - back.top()) / back.height();
            self.banner(ui, back, t, banner, photo);
        }
    }

    fn artist_buttons(&mut self, ui: &mut Ui, at: Pos2, right: f32, a: &ArtistPage, key: &str) {
        let label = "All songs";
        let x = self.play_buttons(ui, at, key, &a.top) + 10.0;
        let r = Rect::from_min_size(pos2(x, at.y), vec2(button_w(ui, Lead::Nothing, label) + 8.0, 44.0));
        // (The tab with the same name is right below when there's no room for it here.)
        let fits = r.right() <= right;
        if fits && button(ui, r, Lead::Nothing, label, Look::Soft, Id::unique(("artist-all", key))).clicked() {
            self.artists.view.go_to(ArtistTab::Songs, None);
        }
    }
}

/// The facts under the name, side by side, on as many lines as that takes.
struct Facts {
    parts: Vec<(Vec2, Arc<Galley>)>,
    h: f32,
}

impl Facts {
    fn new(ui: &Ui, facts: Vec<String>, w: f32) -> Self {
        let (mut parts, mut h) = (Vec::new(), 0.0);
        let mut at = Vec2::ZERO;
        for fact in facts {
            let g = ui.painter().layout(fact, semi(14.0), Color32::from_white_alpha(215), w);
            let size = g.size();
            if at.x > 0.0 && at.x + size.x > w {
                at = vec2(0.0, at.y + size.y + 2.0);
            }
            h = at.y + size.y;
            parts.push((at, g));
            at.x += size.x + 22.0;
        }
        Facts { parts, h }
    }

    fn paint(&self, ui: &Ui, at: Pos2) {
        for (offset, g) in &self.parts {
            ui.painter().galley(at + *offset, g.clone(), TEXT);
        }
    }
}

/// An artist's listeners and followers when they're known, else genres and how much they've
/// released.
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
