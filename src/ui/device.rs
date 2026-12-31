//! The devices music plays on: the player on this PC, and others.

use crate::ui::prelude::*;

impl App {
    /// The other device that has the music, playing or paused: what it's called, if known. Only
    /// while there is something to move over to this PC.
    pub fn other_device(&self) -> Option<String> {
        let t = self.pb.track.as_ref().filter(|_| self.pb.elsewhere)?;
        if crate::local::is_local(&t.uri) || (self.pb.remote.is_none() && !self.pb.playing) {
            return None;
        }
        Some(self.pb.remote.as_ref().map_or_else(|| "Another device".to_owned(), |d| d.name.clone()))
    }
}

/// A device of `kind` (Spotify's word for it) as a small picture centred on `c`, `size` tall.
/// Phones and tablets are drawn: the icon fonts have no glyph for them on every system.
pub fn paint_device(p: &Painter, c: Pos2, size: f32, kind: &str, col: Color32) {
    match kind {
        "smartphone" | "tablet" => {
            let w = size * if kind == "tablet" { 0.78 } else { 0.56 };
            let r = Rect::from_center_size(c, vec2(w, size * 0.96));
            p.rect_stroke(r, size * 0.14, Stroke::new(size * 0.095, col), egui::StrokeKind::Inside);
            p.circle_filled(pos2(c.x, r.bottom() - size * 0.17), size * 0.06, col);
        }
        "computer" | "tv" | "game_console" | "cast_video" | "stb" => {
            p.text(c, Align2::CENTER_CENTER, ic::PC, icon(size), col);
        }
        _ => {
            p.text(c, Align2::CENTER_CENTER, ic::VOL3, icon(size), col);
        }
    }
}

/// What to do next while nothing plays.
pub fn idle_message(s: &EngineState) -> &'static str {
    match s {
        EngineState::NeedKey => "Add your Soloist key in Settings to play music.",
        EngineState::Unpaired => "Open Spotify on your phone or PC, tap the devices icon and pick \"Feather\".",
        EngineState::Downloading | EngineState::Starting => "The player is starting.",
        EngineState::Failed(_) => "The player stopped. Check Settings.",
        _ => "Pick a song to start listening.",
    }
}
