//! Resona's look: its colours, typefaces and egui's own style.
//!
//! Colour comes from the music. The window takes a dark tint from the cover that's playing, its
//! surfaces are greys with a trace of the same hue, and one light tone of it marks what's playing
//! (see `tint`). Nothing else is coloured. The full-screen player has a look of its own (`stage`).

use eframe::egui::Color32;
use std::cell::Cell;

mod faces;
mod fonts;
pub mod ic;
pub mod stage;
mod style;

pub use fonts::{body, digits, for_rtl, heavy, icon, install_fonts, semi, typed};
pub use style::{color_style, install_style};

pub const TEXT: Color32 = Color32::from_rgb(0xF3, 0xF3, 0xF6);
/// On light buttons, which are `TEXT` coloured.
pub const INK: Color32 = Color32::from_rgb(0x16, 0x16, 0x18);
pub const DANGER: Color32 = Color32::from_rgb(0xF0, 0x86, 0x7E);

/// The colours of the moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tones {
    /// Behind everything, from the window's top left corner to its bottom right.
    pub frame: [Color32; 2],
    /// The page and the player bar, which lie on the frame.
    pub page: Color32,
    /// A row of the page under the pointer.
    pub hover: Color32,
    /// Fields, menus and the selected place.
    pub raised: Color32,
    /// `raised`, under the pointer.
    pub lifted: Color32,
    pub line: Color32,
    /// Second lines and resting icons.
    pub dim: Color32,
    /// Hints, and labels over groups.
    pub faint: Color32,
    /// Only for what's playing.
    pub live: Color32,
    /// The full-screen player is drawing, with its own typefaces.
    pub stage: bool,
}

thread_local! {
    static NOW: Cell<Tones> = const { Cell::new(stage::TONES) };
}

/// The colours to draw with.
pub fn tone() -> Tones {
    NOW.get()
}

pub fn set_tone(t: Tones) {
    NOW.set(t);
}

/// Corners, by what they're on: the page and the player bar, covers and cards, buttons and
/// fields, small covers in lists.
pub const R_PAGE: u8 = 18;
pub const R_CARD: u8 = 12;
pub const R_CTRL: u8 = 10;
pub const R_ART: u8 = 7;

/// Space between the window's edge, the page and the player bar.
pub const GAP: f32 = 10.0;
pub const SIDEBAR_W: f32 = 216.0;
/// The sidebar folded to icons and covers.
pub const SIDEBAR_RAIL: f32 = 68.0;
/// The right column: what's next, and places to go back to.
pub const COLUMN_W: f32 = 276.0;
pub const PLAYER_H: f32 = 84.0;
/// The most a page's content spreads out, however wide the window.
pub const PAGE_MAX: f32 = 1720.0;
/// The page's top row, which stays while the page scrolls under it.
pub const TOP_H: f32 = 72.0;
