//! "Jump back in": places to go back to, in the column or on Home.

use crate::ui::prelude::*;

/// Height of a place to go back to.
pub const JUMP_H: f32 = 54.0;
/// How many places there are at most.
const MOST: usize = 8;

impl App {
    /// Places to go back to: `recent` ones first, then Liked Songs and playlists to fill up.
    fn jump_items(&self, recent: &[Shortcut]) -> Vec<Shortcut> {
        let me = self.me.as_ref().map_or("", |m| &m.id);
        let what = |p: &Playlist| {
            if p.owner.id == me { "Playlist".to_owned() } else { format!("Playlist by {}", p.owner.display_name) }
        };
        let mut out: Vec<Shortcut> = recent.iter().take(MOST).cloned().collect();
        for s in &mut out {
            if let Some(p) = s.key.strip_prefix("playlist:").and_then(|id| self.playlist(id)) {
                s.subtitle = what(p);
            }
        }
        let liked =
            Shortcut { key: "liked".into(), title: "Liked Songs".into(), subtitle: "Your library".into(), image: None };
        let playlists = self.library.playlists.iter().map(|p| Shortcut {
            key: format!("playlist:{}", p.id),
            title: p.name.clone(),
            subtitle: what(p),
            image: model::pick_image(&p.images, 120),
        });
        for s in std::iter::once(liked).chain(playlists) {
            if out.len() >= MOST {
                break;
            }
            if !out.iter().any(|o| o.key == s.key) {
                out.push(s);
            }
        }
        out
    }

    /// The places at the foot of the column, `inner`: as many as leave the queue most of its height.
    /// Returns the height they take.
    pub fn column_jumps(&mut self, ui: &mut Ui, inner: Rect) -> f32 {
        const STEP: f32 = JUMP_H + 8.0;
        let mut items = self.home.as_ref().map(|h| self.jump_items(&h.jump)).unwrap_or_default();
        let room = ((inner.height() - 420.0) / STEP).floor().clamp(0.0, 5.0) as usize;
        items.truncate(if room < 2 { 0 } else { room });
        // (Home has them if this doesn't.)
        self.page.column_jumps = !items.is_empty();
        if items.is_empty() {
            return 0.0;
        }
        let h = 46.0 + items.len() as f32 * STEP;
        let top = inner.bottom() - h;
        let head = pos2(inner.left(), top + 24.0);
        ui.painter().text(head, Align2::LEFT_CENTER, "Jump back in", heavy(18.0), TEXT);
        for (i, it) in items.iter().enumerate() {
            let at = pos2(inner.left() - 8.0, top + 46.0 + i as f32 * STEP);
            self.jump_card(ui, Rect::from_min_size(at, vec2(inner.width() + 8.0, JUMP_H)), it, tone().card);
        }
        h
    }

    /// The same as rows of cards, for Home. `gap` is left below them.
    pub fn jump_shelf(&mut self, ui: &mut Ui, recent: &[Shortcut], gap: f32) {
        let mut items = self.jump_items(recent);
        let w = ui.available_width();
        let cols = ((w + 10.0) / 250.0).floor().clamp(1.0, 4.0) as usize;
        // Whole rows only, two of them at most (or a few single ones).
        let keep = items.len().min(if cols == 1 { 4 } else { cols * 2 });
        items.truncate(if keep >= cols { keep - keep % cols } else { keep });
        if items.is_empty() {
            return;
        }
        section_head(ui, "Jump back in", None);
        let cw = (w - 10.0 * (cols as f32 - 1.0)) / cols as f32;
        for row in items.chunks(cols) {
            let (r, _) = ui.allocate_exact_size(vec2(w, JUMP_H), Sense::hover());
            for (i, it) in row.iter().enumerate() {
                let at = pos2(r.left() + i as f32 * (cw + 10.0), r.top());
                self.jump_card(ui, Rect::from_min_size(at, vec2(cw, JUMP_H)), it, tone().hover);
            }
            ui.add_space(4.0);
        }
        ui.add_space(gap - 4.0);
    }

    /// A place to go back to, on a card of colour `fill`.
    fn jump_card(&mut self, ui: &mut Ui, r: Rect, it: &Shortcut, fill: Color32) {
        let resp = ui.interact(r, Id::unique(("jump", &it.key)), Sense::click());
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        describe(&resp, &it.title);
        let lit = ui.rect_contains_pointer(r) || menu_open(ui, &resp);
        ui.painter().rect_filled(r, R_CARD, lerp_color(fill, tone().raised, hover_t(ui, resp.id, lit)));
        let a = Rect::from_min_size(pos2(r.left() + 8.0, r.center().y - 19.0), vec2(38.0, 38.0));
        let round = if it.key.starts_with("artist:") { 19 } else { R_ART };
        if it.key == "liked" {
            liked_art(ui.painter(), a, round);
        } else {
            art(ui, a, it.image.as_deref(), round, ic::NOTE);
        }
        let here = self.is_ctx(&it.key);
        let end = pos2(r.right() - 22.0, r.center().y);
        let x = a.right() + 11.0;
        text_pair(ui, pos2(x, r.center().y), end.x - 18.0 - x, &it.title, &it.subtitle, here);
        if here && !lit {
            playing_bars(ui, end, self.pb.playing);
            resp.context_menu(|ui| self.place_menu(ui, &it.key));
        } else {
            let more = more_btn(ui, end, if lit { tone().dim } else { tone().faint }, resp.id.with("more"));
            row_menu(&resp, &more, |ui| self.place_menu(ui, &it.key));
        }
        if resp.clicked() {
            self.acts.extend(Route::from_key(&it.key).map(Act::Go));
        }
    }
}
