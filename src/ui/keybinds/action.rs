//! What a keyboard shortcut can do.

use super::Binding;
use eframe::egui::Key;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Action {
    PlayPause,
    Next,
    Previous,
    SeekForward,
    SeekBack,
    VolumeUp,
    VolumeDown,
    Mute,
    Shuffle,
    Repeat,
    Like,
    Search,
    Back,
    Forward,
    ToggleSidebar,
    ToggleQueue,
    Lyrics,
    NowPlaying,
    Fullscreen,
    Settings,
    Queue,
    History,
}

impl Action {
    pub const ALL: [Action; 22] = [
        Action::PlayPause,
        Action::Next,
        Action::Previous,
        Action::SeekForward,
        Action::SeekBack,
        Action::VolumeUp,
        Action::VolumeDown,
        Action::Mute,
        Action::Shuffle,
        Action::Repeat,
        Action::Like,
        Action::Search,
        Action::Back,
        Action::Forward,
        Action::ToggleSidebar,
        Action::ToggleQueue,
        Action::Queue,
        Action::History,
        Action::Lyrics,
        Action::NowPlaying,
        Action::Fullscreen,
        Action::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Action::PlayPause => "Play / pause",
            Action::Next => "Next track",
            Action::Previous => "Previous track",
            Action::SeekForward => "Skip forward 10 seconds",
            Action::SeekBack => "Skip back 10 seconds",
            Action::VolumeUp => "Volume up",
            Action::VolumeDown => "Volume down",
            Action::Mute => "Mute / unmute",
            Action::Shuffle => "Shuffle on / off",
            Action::Repeat => "Repeat: off, all, one",
            Action::Like => "Like / unlike the current song",
            Action::Search => "Search",
            Action::Back => "Go back",
            Action::Forward => "Go forward",
            Action::ToggleSidebar => "Collapse / expand the sidebar",
            Action::ToggleQueue => "Show / hide up next",
            Action::Lyrics => "Lyrics",
            Action::NowPlaying => "Full-screen player",
            Action::Fullscreen => "Full screen",
            Action::Settings => "Settings",
            Action::Queue => "Queue",
            Action::History => "Recently played",
        }
    }

    /// Which group the action is listed under in Settings.
    pub fn group(self) -> &'static str {
        match self {
            Action::PlayPause
            | Action::Next
            | Action::Previous
            | Action::SeekForward
            | Action::SeekBack
            | Action::Shuffle
            | Action::Repeat
            | Action::Like => "Playback",
            Action::VolumeUp | Action::VolumeDown | Action::Mute => "Volume",
            _ => "Navigation",
        }
    }

    /// Holding the keys repeats the action (for stepping volume or position).
    pub fn repeats(self) -> bool {
        matches!(self, Action::SeekForward | Action::SeekBack | Action::VolumeUp | Action::VolumeDown)
    }

    pub(super) fn default_binding(self) -> Option<Binding> {
        let (ctrl, shift, alt) = (Binding::ctrl, Binding::shift, Binding::alt);
        Some(match self {
            // What macOS has for these. Alt with an arrow moves through text there, F11 shows the
            // desktop and ⌘H hides the app.
            Action::Back if cfg!(target_os = "macos") => ctrl(Key::OpenBracket),
            Action::Forward if cfg!(target_os = "macos") => ctrl(Key::CloseBracket),
            Action::Fullscreen if cfg!(target_os = "macos") => Binding { shift: true, ..ctrl(Key::F) },
            Action::History if cfg!(target_os = "macos") => Binding { shift: true, ..ctrl(Key::H) },
            Action::PlayPause => Binding::plain(Key::Space),
            Action::Next => ctrl(Key::ArrowRight),
            Action::Previous => ctrl(Key::ArrowLeft),
            Action::SeekForward => shift(Key::ArrowRight),
            Action::SeekBack => shift(Key::ArrowLeft),
            Action::VolumeUp => ctrl(Key::ArrowUp),
            Action::VolumeDown => ctrl(Key::ArrowDown),
            Action::Mute => Binding::plain(Key::M),
            Action::Shuffle => ctrl(Key::S),
            Action::Repeat => ctrl(Key::R),
            Action::Like => ctrl(Key::L),
            Action::Search => ctrl(Key::K),
            Action::Back => alt(Key::ArrowLeft),
            Action::Forward => alt(Key::ArrowRight),
            Action::ToggleSidebar => ctrl(Key::B),
            Action::ToggleQueue => ctrl(Key::J),
            Action::Lyrics => ctrl(Key::Y),
            Action::NowPlaying => ctrl(Key::F),
            Action::Fullscreen => Binding::plain(Key::F11),
            Action::Settings => ctrl(Key::Comma),
            Action::Queue => Binding { shift: true, ..ctrl(Key::J) },
            Action::History => ctrl(Key::H),
        })
    }
}
