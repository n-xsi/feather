//! The top of artist and profile pages: a round picture, the name and a line about them.

use crate::ui::prelude::*;

pub struct Hero<'a> {
    pub name: &'a str,
    pub photo: Option<&'a str>,
    /// Behind it. Without one it's the colours of the photo.
    pub banner: Option<&'a str>,
    /// The line under the name
    pub facts: Vec<String>,
    /// Shows the first letter if there's no photo, not a person
    pub initial: bool,
    /// Leaves room for a row of them
    pub buttons: bool,
}

impl App {
    /// Returns where the buttons go, 44 high.
    pub(super) fn hero(&mut self, ui: &mut Ui, h: Hero) -> Rect {
        let w = ui.available_width();
        let (d, gap) = portrait_size(w);
        let text_w = w - d - gap;
        let facts = Facts::new(ui, h.facts, text_w);
        let size = fit_title(ui, h.name, text_w, 64.0);
        let title_h = line_galley(ui, h.name, heavy(size), TEXT, text_w).size().y;
        let block = title_h + 6.0 + facts.h + if h.buttons { 20.0 + 44.0 } else { 0.0 };

        // most of the banner is above the portrait
        let above = if h.banner.is_some() { (d * 0.85 - 50.0).max(36.0) } else { 14.0 };
        let hero_h = block.max(d);
        let (rect, _) = ui.allocate_exact_size(vec2(w, above + hero_h + 4.0), Sense::hover());
        let hero = Rect::from_min_size(pos2(rect.left(), rect.top() + above), vec2(w, hero_h));
        self.hero_back(ui, rect.top(), hero, h.banner, h.photo);

        let portrait = Rect::from_min_size(pos2(hero.left(), hero.center().y - d / 2.0), vec2(d, d));
        let round = (d / 2.0) as u8;
        let dark = Color32::from_black_alpha(110);
        let shadow = egui::epaint::Shadow { offset: [0, 8], blur: 32, spread: 0, color: dark };
        ui.painter().add(shadow.as_shape(portrait, round));
        let letter = h.initial && h.photo.is_none();
        art(ui, portrait, h.photo, round, if letter { "" } else { ic::PERSON });
        if letter {
            ui.painter().text(portrait.center(), Align2::CENTER_CENTER, initial(h.name), heavy(d * 0.4), TEXT);
        }

        let mut at = pos2(portrait.right() + gap, hero.center().y - block / 2.0);
        title(ui, at, h.name, size, text_w);
        at.y += title_h + 6.0;
        facts.paint(ui, at);
        at.y += facts.h + 20.0;
        Rect::from_min_max(at, pos2(hero.right(), at.y + 44.0))
    }

    /// From the top of the page to a little below the hero
    fn hero_back(&mut self, ui: &Ui, top: f32, hero: Rect, banner: Option<&str>, photo: Option<&str>) {
        if banner.or(photo).is_none() {
            return;
        }
        let page = ui.clip_rect();
        let below = if banner.is_some() { 48.0 } else { 90.0 };
        let back = Rect::from_min_max(pos2(page.left(), top - TOP_H - 6.0), pos2(page.right(), hero.bottom() + below));
        // the top row gets its background when the name gets there
        self.page.clear_top = (hero.top() - back.top() - TOP_H).max(1.0);
        if ui.is_rect_visible(back) {
            let t = (hero.top() - back.top()) / back.height();
            self.banner(ui, back, t, banner, photo);
        }
    }
}

/// (size, gap beside it)
pub fn portrait_size(w: f32) -> (f32, f32) {
    let d = (w * 0.22).clamp(96.0, 188.0).floor();
    (d, if w >= 700.0 { 30.0 } else { 20.0 })
}

/// Wraps.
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
