//! The full-screen player: the cover, the controls and the lyrics, over a drifting gradient of the
//! cover's colours. With the pointer at rest, or outside the window, only the song and the lyrics
//! stay.

mod corners;
mod field;
mod rest;
mod transport;
mod volume;

pub use field::Backdrop;

use crate::ui::{prelude::*, window::drag_zone};
use field::Wash;
use rest::Rest;

/// Round enough for the cover, and the volume's panel.
const ROUND: u8 = 12;

pub struct Stage {
    pub open: bool,
    /// Lyrics are shown beside the cover.
    lyrics: bool,
    /// The window is in real full screen, which it only is with this player.
    pub fullscreen: bool,
    /// A change of that to send to the window.
    pending: Option<bool>,
    rest: Rest,
    wash: Wash,
}

impl Default for Stage {
    fn default() -> Self {
        Stage {
            open: false,
            lyrics: true,
            fullscreen: false,
            pending: None,
            rest: Rest::default(),
            wash: Wash::default(),
        }
    }
}

impl Stage {
    /// Open the player, or leave it (and with it, real full screen).
    pub fn show(&mut self, on: bool) {
        self.open = on;
        if !on {
            self.set_fullscreen(false);
        }
    }

    pub fn set_fullscreen(&mut self, on: bool) {
        if on != self.fullscreen {
            self.fullscreen = on;
            self.pending = Some(on);
        }
        if on {
            self.open = true;
        }
    }

    /// Tell the window about a change to real full screen, or from it.
    pub fn send_fullscreen(&mut self, ctx: &egui::Context) {
        if let Some(on) = self.pending.take() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(on));
        }
    }
}

impl App {
    pub fn stage_view(&mut self, ui: &mut Ui) {
        let full = ui.max_rect();
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        self.stage.rest.update(&ctx, now, self.pb.volume);
        // In a window, the top strip moves it (buttons drawn later take their clicks).
        if !self.stage.fullscreen {
            drag_zone(ui, Rect::from_min_size(full.min, vec2(full.width(), 84.0)), "fs-drag");
        }
        if self.pb.playing {
            ctx.request_repaint_after(Duration::from_millis(120));
        }
        let track = self.pb.track.clone();
        self.stage.wash.follow(&ctx, track.as_ref().and_then(|t| t.image(64)), now);
        let field = self.stage.wash.field(&ctx, full, now);
        field.paint(ui.painter());
        let backdrop = Backdrop::Field(field);

        // 0 with the controls up, 1 with them gone. Without them the cover grows into their place.
        let away = self.stage.rest.away.x;
        let lyrics = self.stage.lyrics && track.is_some();
        let (left, right) = halves(full, self.fit == Fit::Slim, lyrics);
        let cover = cover_in(left, away);
        stage_cover(ui, cover, track.as_ref());
        let below = pos2(left.center().x, cover.bottom() + 30.0);
        let end = song_names(ui, below, (cover.width() + 120.0).min(left.width() - 60.0), track.as_ref());

        let live = !self.stage.rest.asleep;
        if let Some(r) = right {
            // Larger in larger windows.
            let size = (full.height() * 0.046).min(r.width() * 0.085).clamp(24.0, 54.0);
            self.lyrics_sheet(ui, r, size, backdrop, live);
            let held = self.lyrics_credit(ui, pos2(r.left(), full.bottom() - 46.0));
            self.stage.rest.held |= held;
        }

        // Everything below fades and sinks away at rest.
        if away < 0.99 {
            let sink = vec2(0.0, 24.0 * away);
            // Wide enough for the buttons, however small the cover is.
            let w = cover.width().max(380.0).min(left.width() - 40.0);
            inside(ui, full, |ui| {
                if !live {
                    ui.disable();
                }
                ui.set_opacity(1.0 - smooth(away));
                self.stage_transport(ui, pos2(below.x, end) + sink, w, backdrop);
                self.stage_corners(ui, full.translate(sink), cover);
            });
        }
    }
}

/// Where the song goes, and the lyrics. The transport needs its room: narrow windows give it more
/// of the width, and the narrowest all of it (the Lyrics page still has them).
fn halves(full: Rect, narrow: bool, lyrics: bool) -> (Rect, Option<Rect>) {
    if !lyrics || full.width() < 600.0 {
        return (full, None);
    }
    let (share, margin) = if narrow { (0.54, 24.0) } else { (0.46, 80.0) };
    let split = full.left() + full.width() * share;
    let right =
        Rect::from_min_max(pos2(split + 20.0, full.top() + 56.0), pos2(full.right() - margin, full.bottom() - 64.0));
    (Rect::from_min_max(full.min, pos2(split, full.bottom())), Some(right))
}

/// The cover's place: centred in its half, with room for what goes below it.
fn cover_in(half: Rect, away: f32) -> Rect {
    let size = |share: f32, high: f32, most: f32| (half.width() * share).min(half.height() * high).min(most).max(160.0);
    let w = egui::lerp(size(0.62, 0.46, 520.0)..=size(0.70, 0.56, 560.0), away);
    let h = w + egui::lerp(230.0..=104.0, away);
    Rect::from_min_size(pos2(half.center().x - w / 2.0, half.center().y - h / 2.0), vec2(w, w))
}

fn stage_cover(ui: &Ui, cover: Rect, track: Option<&Track>) {
    let dark = Color32::from_black_alpha(140);
    let shadow = egui::epaint::Shadow { offset: [0, 18], blur: 60, spread: 0, color: dark };
    ui.painter().add(shadow.as_shape(cover, ROUND));
    let px = (560.0 * ui.ctx().pixels_per_point()) as u32;
    art_for(ui, cover, track.and_then(|t| t.image(px)).as_deref(), ROUND, ic::NOTE, 560.0);
}

/// The song and its artists, centred below `at`. Returns where the controls go.
fn song_names(ui: &Ui, at: Pos2, w: f32, track: Option<&Track>) -> f32 {
    let p = ui.painter();
    let Some(t) = track else {
        p.text(at, Align2::CENTER_TOP, "Nothing playing", heavy(28.0), TEXT);
        return at.y + 64.0;
    };
    let mut y = at.y;
    let lines =
        [(t.name.clone(), heavy(30.0), TEXT, 4.0), (t.artist_line(), semi(17.0), Color32::from_white_alpha(190), 24.0)];
    for (text, font, col, below) in lines {
        let g = line_galley(ui, &text, font, col, w);
        let size = g.size();
        p.galley(pos2(at.x - size.x / 2.0, y), g, TEXT);
        y += size.y + below;
    }
    y
}
