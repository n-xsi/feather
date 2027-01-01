//! Feather's look: its colours, typefaces and egui's own style.
//!
//! Colour comes from the music, or from a theme. The window takes a dark tint from the cover that's
//! playing, its surfaces are greys with a trace of the same hue, and one light tone of it marks
//! what's playing (see `tint` and `seed`). Nothing else is coloured.

use eframe::egui::Color32;
use std::cell::Cell;

mod faces;
mod fonts;
pub mod ic;
mod seed;
mod style;

pub use fonts::{body, digits, for_rtl, heavy, icon, install_fonts, mark_font, semi, typed};
pub use seed::Seed;
#[cfg(test)]
pub use seed::tests as seed_tests;
pub use style::{color_style, install_style};

pub const TEXT: Color32 = Color32::from_rgb(0xF3, 0xF3, 0xF6);
/// On light buttons, which are `TEXT` coloured.
pub const INK: Color32 = Color32::from_rgb(0x16, 0x16, 0x18);
pub const DANGER: Color32 = Color32::from_rgb(0xF3, 0x95, 0x8D);

/// The colours of the moment.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tones {
    /// Behind everything, from the window's top left corner to its bottom right.
    pub frame: [Color32; 2],
    /// The page and the player bar, which lie on the frame.
    pub page: Color32,
    /// A card that isn't on the page.
    pub card: Color32,
    /// A row of the page under the pointer.
    pub hover: Color32,
    /// Fields, buttons and the selected place.
    pub raised: Color32,
    /// `raised`, under the pointer.
    pub lifted: Color32,
    /// What lies over everything else, like menus, and a row of one under the pointer.
    pub menu: Color32,
    pub menu_hot: Color32,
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

impl Tones {
    /// The same for the full-screen player, whose surfaces lie on colours that move: they're see-through.
    pub fn on_stage(self) -> Self {
        let white = Color32::from_white_alpha;
        Tones {
            card: white(24),
            hover: white(24),
            raised: white(32),
            lifted: white(50),
            line: white(28),
            dim: white(178),
            faint: white(145),
            stage: true,
            ..self
        }
    }
}

thread_local! {
    static NOW: Cell<Tones> = Cell::new(Seed::default().tones());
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
pub const TOP_H: f32 = 52.0;
/// Vertical center of the top row. The logo and the window buttons line up with it.
pub const TOP_LINE: f32 = GAP + TOP_H / 2.0;
/// Bottom padding of a page.
pub const PAGE_END: f32 = 38.0;
