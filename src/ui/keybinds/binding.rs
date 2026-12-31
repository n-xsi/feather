//! A key with its modifiers, as it's pressed, shown and stored.

use eframe::egui::{Key, Modifiers};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Binding {
    /// Ctrl, or Command on a Mac.
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
    pub key: Key,
}

impl Binding {
    pub(super) fn plain(key: Key) -> Self {
        Self { ctrl: false, shift: false, alt: false, key }
    }
    pub(super) fn ctrl(key: Key) -> Self {
        Self { ctrl: true, ..Self::plain(key) }
    }
    pub(super) fn shift(key: Key) -> Self {
        Self { shift: true, ..Self::plain(key) }
    }
    pub(super) fn alt(key: Key) -> Self {
        Self { alt: true, ..Self::plain(key) }
    }

    pub fn from_event(key: Key, m: Modifiers) -> Self {
        Self { ctrl: m.ctrl || m.command, shift: m.shift, alt: m.alt, key }
    }

    /// Without Ctrl or Alt the keys would also type text, so the shortcut only works while no
    /// text field has focus.
    pub fn types_text(&self) -> bool {
        !self.ctrl
            && !self.alt
            && !matches!(
                self.key,
                Key::F1
                    | Key::F2
                    | Key::F3
                    | Key::F4
                    | Key::F5
                    | Key::F6
                    | Key::F7
                    | Key::F8
                    | Key::F9
                    | Key::F10
                    | Key::F11
                    | Key::F12
                    | Key::Escape
            )
    }

    /// The keys as they're written in the menus, e.g. "Ctrl+Shift+K", or "⇧⌘K" on a Mac.
    pub fn text(&self) -> String {
        if !cfg!(target_os = "macos") {
            return self.spelled();
        }
        let mods = [(self.alt, "⌥"), (self.shift, "⇧"), (self.ctrl, "⌘")];
        mods.into_iter().filter(|m| m.0).map(|m| m.1).chain([key_text(self.key)]).collect()
    }

    fn spelled(&self) -> String {
        let mut parts: Vec<&str> = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        parts.push(key_text(self.key));
        parts.join("+")
    }

    pub(super) fn parse(s: &str) -> Option<Self> {
        let mut b = Binding::plain(Key::Space);
        let mut key = None;
        for p in s.split('+') {
            match p {
                "Ctrl" => b.ctrl = true,
                "Alt" => b.alt = true,
                "Shift" => b.shift = true,
                other => key = Key::from_name(other).or_else(|| text_key(other)),
            }
        }
        b.key = key?;
        Some(b)
    }

    /// The form stored in keybinds.json.
    pub(super) fn store(&self) -> String {
        let mut s = self.spelled();
        // Keys shown as symbols are stored by name so they read back.
        if let Some(sym) = s.rsplit('+').next().filter(|k| text_key(k).is_some()) {
            let len = s.len() - sym.len();
            s.truncate(len);
            s.push_str(self.key.name());
        }
        s
    }
}

fn key_text(k: Key) -> &'static str {
    match k {
        Key::ArrowLeft => "←",
        Key::ArrowRight => "→",
        Key::ArrowUp => "↑",
        Key::ArrowDown => "↓",
        Key::Comma => ",",
        Key::Period => ".",
        Key::Slash => "/",
        Key::Minus => "-",
        Key::Equals => "=",
        Key::Semicolon => ";",
        Key::Backslash => "\\",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        Key::Backtick => "`",
        Key::Quote => "'",
        other => other.name(),
    }
}

fn text_key(s: &str) -> Option<Key> {
    [
        Key::ArrowLeft,
        Key::ArrowRight,
        Key::ArrowUp,
        Key::ArrowDown,
        Key::Comma,
        Key::Period,
        Key::Slash,
        Key::Minus,
        Key::Equals,
        Key::Semicolon,
        Key::Backslash,
        Key::OpenBracket,
        Key::CloseBracket,
        Key::Backtick,
        Key::Quote,
    ]
    .into_iter()
    .find(|k| key_text(*k) == s)
}
