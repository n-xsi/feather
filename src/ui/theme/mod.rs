//! Colours, fonts and egui's style.
//!
//! The window takes a dark tint from the cover or the theme. Surfaces are greys with a bit of the
//! same hue, and one light tone marks what's playing (see `tint` and `seed`). Nothing else has a
//! colour.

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
/// On light buttons
pub const INK: Color32 = Color32::from_rgb(0x16, 0x16, 0x18);
pub const DANGER: Color32 = Color32::from_rgb(0xF3, 0x95, 0x8D);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tones {
    /// Behind everything, top left to bottom right
    pub frame: [Color32; 2],
    /// The page and the player bar
    pub page: Color32,
    /// Cards that aren't on the page
    pub card: Color32,
    /// Hovered rows
    pub hover: Color32,
    /// Fields, buttons and the open place
    pub raised: Color32,
    /// `raised` on hover
    pub lifted: Color32,
    /// Menus, and their hovered rows
    pub menu: Color32,
    pub menu_hot: Color32,
    pub line: Color32,
    /// Second lines and icons
    pub dim: Color32,
    /// Hints and small labels
    pub faint: Color32,
    /// Only for what's playing
    pub live: Color32,
    /// Full screen is drawing, with its own fonts
    pub stage: bool,
}

impl Tones {
    /// Full screen has moving colours behind it, so its surfaces are see-through.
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

pub fn tone() -> Tones {
    NOW.get()
}

pub fn set_tone(t: Tones) {
    NOW.set(t);
}

/// Corners: page and player bar, covers and cards, buttons and fields, small covers
pub const R_PAGE: u8 = 18;
pub const R_CARD: u8 = 12;
pub const R_CTRL: u8 = 10;
pub const R_ART: u8 = 7;

/// Around the page and the player bar
pub const GAP: f32 = 10.0;
pub const SIDEBAR_W: f32 = 216.0;
/// Folded
pub const SIDEBAR_RAIL: f32 = 68.0;
pub const COLUMN_W: f32 = 276.0;
pub const PLAYER_H: f32 = 84.0;
/// Content doesn't get wider than this
pub const PAGE_MAX: f32 = 1720.0;
/// The top row, pages scroll under it
pub const TOP_H: f32 = 52.0;
/// Vertical center of the top row. The logo and the window buttons line up with it.
pub const TOP_LINE: f32 = GAP + TOP_H / 2.0;
/// Bottom padding of a page.
pub const PAGE_END: f32 = 38.0;
