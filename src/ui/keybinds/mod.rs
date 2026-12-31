//! Keyboard shortcuts: the actions that can be bound, their defaults, and matching key presses.
//! Custom bindings are kept in `keybinds.json` in the data folder.

mod action;
mod binding;

pub use action::Action;
pub use binding::Binding;

use crate::config::data_dir;
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};

/// The bindings in use: the defaults, with the user's changes on top.
#[derive(Clone, Debug, PartialEq)]
pub struct Keybinds {
    map: BTreeMap<Action, Option<Binding>>,
}

/// keybinds.json: only what differs from the defaults ("" = unbound).
#[derive(Default, Serialize, Deserialize)]
struct Stored(BTreeMap<Action, String>);

impl Default for Keybinds {
    fn default() -> Self {
        Self { map: Action::ALL.iter().map(|a| (*a, a.default_binding())).collect() }
    }
}

impl Keybinds {
    fn path() -> PathBuf {
        data_dir().join("keybinds.json")
    }

    pub fn load() -> Self {
        let mut k = Self::default();
        let stored: Stored =
            std::fs::read_to_string(Self::path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        for (a, s) in stored.0 {
            k.map.insert(a, if s.is_empty() { None } else { Binding::parse(&s).or(a.default_binding()) });
        }
        k
    }

    pub fn save(&self) {
        let defaults = Self::default();
        let changed: BTreeMap<Action, String> = self
            .map
            .iter()
            .filter(|(a, b)| defaults.map.get(a) != Some(b))
            .map(|(a, b)| (*a, b.map(|b| b.store()).unwrap_or_default()))
            .collect();
        let _ = std::fs::create_dir_all(data_dir());
        if let Ok(s) = serde_json::to_string_pretty(&Stored(changed)) {
            let _ = std::fs::write(Self::path(), s);
        }
    }

    pub fn get(&self, a: Action) -> Option<Binding> {
        self.map.get(&a).copied().flatten()
    }

    /// `what` a button does, with the keys that do the same.
    pub fn tip(&self, what: &str, a: Action) -> String {
        self.get(a).map_or_else(|| what.to_owned(), |b| format!("{what} ({})", b.text()))
    }

    pub fn is_default(&self, a: Action) -> bool {
        self.get(a) == a.default_binding()
    }

    pub fn all_default(&self) -> bool {
        *self == Self::default()
    }

    /// Bind `a` to `b`. Another action that had `b` loses it; that action is returned.
    pub fn set(&mut self, a: Action, b: Option<Binding>) -> Option<Action> {
        let mut taken = None;
        if let Some(b) = b {
            for (other, ob) in self.map.iter_mut() {
                if *other != a && *ob == Some(b) {
                    *ob = None;
                    taken = Some(*other);
                }
            }
        }
        self.map.insert(a, b);
        taken
    }

    pub fn reset(&mut self, a: Action) -> Option<Action> {
        self.set(a, a.default_binding())
    }

    /// Actions whose keys were pressed this frame. `typing` is true while a text field has focus.
    pub fn pressed(&self, input: &egui::InputState, typing: bool) -> Vec<Action> {
        let mut out = Vec::new();
        for e in &input.events {
            let egui::Event::Key { key, pressed: true, repeat, modifiers, .. } = e else { continue };
            let hit = Binding::from_event(*key, *modifiers);
            for (a, b) in &self.map {
                if *b == Some(hit) && (!*repeat || a.repeats()) && !(typing && hit.types_text()) {
                    out.push(*a);
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Key;

    #[test]
    fn bindings_survive_a_save_round_trip() {
        for b in [
            Binding::ctrl(Key::Comma),
            Binding { ctrl: true, shift: true, alt: false, key: Key::ArrowUp },
            Binding::plain(Key::Space),
            Binding::alt(Key::F5),
        ] {
            assert_eq!(Binding::parse(&b.store()), Some(b), "{}", b.store());
        }
        let all = Binding { ctrl: true, shift: true, alt: true, key: Key::ArrowRight };
        assert_eq!(all.text(), if cfg!(target_os = "macos") { "⌥⇧⌘→" } else { "Ctrl+Alt+Shift+→" });
        assert_eq!(all.store(), "Ctrl+Alt+Shift+Right", "the same everywhere");
    }

    #[test]
    fn a_key_moves_from_one_action_to_another() {
        let mut k = Keybinds::default();
        let space = Binding::plain(Key::Space);
        assert_eq!(k.set(Action::Mute, Some(space)), Some(Action::PlayPause));
        assert_eq!(k.get(Action::PlayPause), None);
        assert_eq!(k.get(Action::Mute), Some(space));
        assert!(!k.all_default());
        k.reset(Action::PlayPause);
        assert_eq!(k.get(Action::Mute), None, "resetting takes the key back");
    }

    #[test]
    fn defaults_are_unique() {
        let k = Keybinds::default();
        let mut seen = std::collections::HashSet::new();
        for a in Action::ALL {
            if let Some(b) = k.get(a) {
                assert!(seen.insert(b.text()), "{} is bound twice", b.text());
            }
        }
    }
}
