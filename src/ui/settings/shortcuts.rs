//! Settings, Shortcuts: what the keys do. Click one to record another.

use super::parts::{section, setting_row};
use crate::ui::{
    keybinds::{Action, Binding, Keybinds},
    prelude::*,
};

impl App {
    pub(super) fn shortcut_settings(&mut self, ui: &mut Ui) {
        self.record_shortcut(ui);
        let reset = if self.keybinds.all_default() { "" } else { "Reset all" };
        let room = if reset.is_empty() { 0.0 } else { button_w(ui, Lead::Nothing, reset) + 16.0 };
        ui.horizontal(|ui| {
            ui.set_min_height(36.0);
            let how = "Click a shortcut, then press the new keys. Backspace removes it.";
            ui.label(wrap_galley(ui, how, body(14.0), tone().dim, ui.available_width() - room, 3));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if !reset.is_empty() && btn(ui, reset, Look::Soft, true).clicked() {
                    self.keybinds = Keybinds::default();
                    self.keybinds.save();
                    self.settings_page.recording = None;
                }
            });
        });
        ui.add_space(18.0);
        for group in ["Playback", "Volume", "Navigation"] {
            section(ui, group, |ui| {
                for a in Action::ALL.into_iter().filter(|a| a.group() == group) {
                    setting_row(ui, a.label(), "", |ui| self.shortcut_control(ui, a));
                }
            });
        }
        section(ui, "Always on", |ui| {
            for (k, d) in [
                ("Esc", "Leave the full-screen player"),
                ("Mouse side buttons", "Go back and forward"),
                ("Double-click", "Play a song"),
                ("Right-click", "Everything else you can do with it"),
            ] {
                setting_row(ui, d, "", |ui| {
                    ui.label(egui::RichText::new(k).font(semi(13.5)).color(tone().dim));
                });
            }
        });
    }

    fn shortcut_control(&mut self, ui: &mut Ui, a: Action) {
        let recording = self.settings_page.recording == Some(a);
        let text = match (recording, self.keybinds.get(a)) {
            (true, _) => "Press the keys".to_owned(),
            (false, Some(b)) => b.text(),
            (false, None) => "Not set".to_owned(),
        };
        let unset = !recording && self.keybinds.get(a).is_none();
        if key_chip(ui, &text, recording, unset, Id::unique(("key", a.label()))).clicked() {
            self.settings_page.recording = if recording { None } else { Some(a) };
        }
        if !self.keybinds.is_default(a) {
            ui.add_space(6.0);
            if link(ui, "Reset").clicked() {
                if let Some(other) = self.keybinds.reset(a) {
                    self.toast(format!("Removed from \"{}\"", other.label()));
                }
                self.keybinds.save();
            }
        }
    }

    /// While recording, the next key press (with its modifiers) becomes the shortcut.
    fn record_shortcut(&mut self, ui: &mut Ui) {
        let Some(a) = self.settings_page.recording else { return };
        let pressed = ui.input(|i| {
            i.events.iter().find_map(|e| match e {
                egui::Event::Key { key, pressed: true, repeat: false, modifiers, .. } => Some((*key, *modifiers)),
                _ => None,
            })
        });
        let Some((key, mods)) = pressed else { return };
        // Keep the key from also acting on the page (Space pressing a button, Esc, ...).
        ui.input_mut(|i| i.events.retain(|e| !matches!(e, egui::Event::Key { .. } | egui::Event::Text(_))));
        self.settings_page.recording = None;
        let none = !mods.ctrl && !mods.alt && !mods.shift && !mods.command;
        match key {
            Key::Escape if none => return,
            Key::Backspace | Key::Delete if none => {
                self.keybinds.set(a, None);
            }
            _ => {
                let new = Binding::from_event(key, mods);
                if let Some(other) = self.keybinds.set(a, Some(new)) {
                    let (keys, before, now) = (new.text(), other.label(), a.label());
                    self.toast(format!("{keys} was used for \"{before}\"; it's now \"{now}\""));
                }
            }
        }
        self.keybinds.save();
    }
}

/// A keyboard shortcut to click; `active` while it waits for new keys.
fn key_chip(ui: &mut Ui, text: &str, active: bool, unset: bool, id: Id) -> Response {
    let size = vec2((text_width(ui, text, semi(13.5)) + 26.0).max(64.0), 34.0);
    let (r, _) = ui.allocate_exact_size(size, Sense::hover());
    let resp = ui.interact(r, id, Sense::click());
    let t = hover_t(ui, id, resp.hovered());
    let (fill, ink) = if active {
        (TEXT, INK)
    } else {
        (lerp_color(tone().raised, tone().lifted, t), if unset { tone().dim } else { TEXT })
    };
    ui.painter().rect_filled(r, R_CTRL, fill);
    ui.painter().text(r.center(), Align2::CENTER_CENTER, text, semi(13.5), ink);
    describe(&resp, text);
    resp.on_hover_cursor(CursorIcon::PointingHand)
}
