//! The full-screen player: the cover, the controls, and the lyrics or the queue, over a drifting
//! gradient of the cover's colours. With the pointer at rest, or outside the window, the controls
//! leave.

mod beside;
mod corners;
mod field;
mod rest;
mod transport;
mod volume;

pub use beside::Beside;
pub use field::Field;

use crate::ui::{prelude::*, surface::Backdrop, tint::Tint, window::drag_zone};
use field::Wash;
use rest::Rest;

/// Round enough for the cover, and the volume's panel.
const ROUND: u8 = 12;
/// Narrower windows only have room for the cover.
const ROOM: f32 = 600.0;

#[derive(Default)]
pub struct Stage {
    pub open: bool,
    pub beside: Beside,
    /// The window is in real full screen, which it only is with this player.
    pub fullscreen: bool,
    /// A change of that to send to the window.
    pending: Option<bool>,
    rest: Rest,
    wash: Wash,
    /// Its own colours, while the rest of the window stays with a theme.
    pub tint: Tint,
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
        let track = self.pb.track.clone();
        if self.look.changing || self.look.stage_follows {
            self.stage.wash.follow(&ctx, track.as_ref().and_then(|t| t.image(64)), now);
        } else {
            self.stage.wash.stay(self.look.colors().seed().palette(), now);
        }
        let field = self.stage.wash.field(&ctx, full, now);
        field.paint(ui.painter());
        let backdrop = Backdrop::Field(field);

        // 0 with the controls up, 1 with them gone. Without them the cover grows into their place.
        let away = self.stage.rest.away.x;
        let beside = self.stage.beside != Beside::Nothing && track.is_some();
        let (left, right) = halves(full, self.fit == Fit::Slim, beside);
        let cover = cover_in(left, away);
        stage_cover(ui, cover, track.as_ref());
        let below = pos2(left.center().x, cover.bottom() + 30.0);
        let end = song_names(ui, below, (cover.width() + 120.0).min(left.width() - 60.0), track.as_ref());

        let live = !self.stage.rest.asleep;
        self.watch_pointer(&ctx, !live);
        if let Some(r) = right {
            self.stage_beside(ui, r, full, backdrop, live);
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

/// Where the song goes, and what's beside it. The transport needs its room: narrow windows give it
/// more of the width, and the narrowest all of it (the lyrics and the queue have pages too).
fn halves(full: Rect, narrow: bool, beside: bool) -> (Rect, Option<Rect>) {
    if !beside || full.width() < ROOM {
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
