use super::{
    SettingsTab,
    parts::{section, setting_row, toggle},
    theme_card::{LABEL_H, new_card, theme_card},
};
use crate::ui::{
    appearance::{Colors, PRESETS, Pick},
    prelude::*,
};

impl App {
    pub(super) fn customization(&mut self, ui: &mut Ui) {
        let before = self.look.clone();
        section(ui, "", |ui| self.style_settings(ui));
        // the new theme's editor may be below the window
        let made = std::mem::take(&mut self.settings_page.made_theme);
        let mut new = false;
        section(ui, "Themes", |ui| {
            quiet(ui, "Pick one or make your own. New ones start with the colours you have now.");
            ui.add_space(14.0);
            new = self.themes(ui);
        });
        if !self.look.changing {
            if let Pick::Own(i) = self.look.picked {
                let r = self.theme_editor(ui, i);
                if made {
                    ui.scroll_to_rect(r.expand(16.0), None);
                }
            }
            section(ui, "", |ui| {
                let desc = "Full screen still takes its colours from the cover.";
                setting_row(ui, "Covers in full screen", desc, |ui| {
                    toggle(ui, &mut self.look.stage_follows, "Covers in full screen");
                });
            });
        }
        if new {
            self.new_theme(ui.ctx());
        }
        // save when the mouse lets go, not on every step of a slider
        self.settings_page.unsaved |= self.look != before;
        if self.settings_page.unsaved && !ui.input(|i| i.pointer.any_down()) {
            self.settings_page.unsaved = false;
            self.look.save();
        }
    }

    /// Starts with the colours on screen.
    pub fn new_theme(&mut self, ctx: &egui::Context) {
        self.look.add(Colors::of(self.tint.now(ctx)));
        self.settings_page.tab = SettingsTab::Customization;
        self.settings_page.made_theme = true;
        self.open(Route::Settings);
        ctx.request_repaint();
    }

    fn style_settings(&mut self, ui: &mut Ui) {
        let desc =
            if self.look.glass { "See-through panels that blur what's behind them." } else { "Plain dark panels." };
        setting_row(ui, "Style", desc, |ui| {
            segments(ui, &mut self.look.glass, &[(false, "Solid"), (true, "Frosted glass")], "style");
        });
        let desc =
            if self.look.changing { "Follow the cover that's playing." } else { "Stay with the theme you pick below." };
        setting_row(ui, "Colours", desc, |ui| {
            segments(ui, &mut self.look.changing, &[(true, "Changing"), (false, "Static")], "colours");
        });
    }

    /// Returns whether the card for a new one was clicked.
    fn themes(&mut self, ui: &mut Ui) -> bool {
        const GAP: f32 = 16.0;
        let presets = PRESETS.iter().map(|(name, c)| (Pick::Preset((*name).to_owned()), (*name).to_owned(), *c));
        let own = self.look.own.iter().enumerate().map(|(i, t)| (Pick::Own(i), t.shown_name().to_owned(), t.colors));
        let all: Vec<(Pick, String, Colors)> = presets.chain(own).collect();

        let w = ui.available_width();
        let cols = ((w + GAP) / (140.0 + GAP)).floor().clamp(2.0, 5.0);
        let card = ((w - GAP * (cols - 1.0)) / cols).floor();
        let size = vec2(card, (card * 0.6).round() + LABEL_H);
        let rows = (all.len() + 1).div_ceil(cols as usize) as f32;
        let (area, _) = ui.allocate_exact_size(vec2(w, rows * (size.y + GAP) - GAP), Sense::hover());
        let place = |i: usize| {
            let (row, col) = (i / cols as usize, i % cols as usize);
            Rect::from_min_size(area.min + vec2(col as f32 * (size.x + GAP), row as f32 * (size.y + GAP)), size)
        };
        let last = place(all.len());
        for (i, (pick, name, colors)) in all.into_iter().enumerate() {
            let on = !self.look.changing && self.look.picked == pick;
            if theme_card(ui, place(i), &format!("{pick:?}"), &name, on, colors) {
                self.look.pick(pick);
            }
        }
        new_card(ui, last, "New theme")
    }
}
