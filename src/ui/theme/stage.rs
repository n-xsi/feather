//! The full-screen player's look, which doesn't follow the rest of the interface.

use super::Tones;
use eframe::egui::Color32;

pub const BG: Color32 = Color32::from_rgb(0x13, 0x13, 0x17);
pub const PANEL: Color32 = Color32::from_rgb(0x1E, 0x1E, 0x24);
pub const LINE_STRONG: Color32 = Color32::from_rgb(0x3D, 0x3D, 0x48);
pub const ACCENT: Color32 = Color32::from_rgb(0x5F, 0x6C, 0xF6);
pub const ACCENT_HOT: Color32 = Color32::from_rgb(0x75, 0x81, 0xFF);

pub const TONES: Tones = Tones {
    frame: [BG, BG],
    page: PANEL,
    hover: Color32::from_rgb(0x2C, 0x2C, 0x34),
    raised: Color32::from_rgb(0x26, 0x26, 0x2D),
    lifted: Color32::from_rgb(0x34, 0x34, 0x3E),
    line: Color32::from_rgb(0x2B, 0x2B, 0x33),
    dim: Color32::from_rgb(0x9B, 0x9B, 0xA8),
    faint: Color32::from_rgb(0x66, 0x66, 0x72),
    live: ACCENT_HOT,
    stage: true,
};
