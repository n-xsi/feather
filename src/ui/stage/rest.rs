//! When the full-screen player's controls are up.

use crate::ui::{prelude::*, preview};

/// They leave once the pointer has been still for a second (leaving the window counts as still),
/// and come back when it moves.
#[derive(Default)]
pub struct Rest {
    pub asleep: bool,
    /// 0 with the controls up, 1 with them gone.
    pub away: Spring,
    /// The pointer is on a control, or drags one: they stay. Set while drawing, for the next frame.
    pub held: bool,
    /// When the pointer last moved, and where it stopped.
    moved_at: f64,
    stopped: Option<Pos2>,
    drawn_at: f64,
    volume: Option<f32>,
    pub volume_open: bool,
    /// The volume's panel shows itself until then, after a change by keyboard.
    pub volume_until: f64,
}

impl Rest {
    const AFTER: f64 = 1.0;

    pub fn update(&mut self, ctx: &egui::Context, now: f64, volume: f32) {
        // Opened just now, or again after a while: start with the controls up.
        let opened = self.volume.is_none() || now - self.drawn_at > 1.0;
        let dt = (now - self.drawn_at) as f32;
        self.drawn_at = now;
        // A volume change (by shortcut, say) brings the controls up too, to show the new level.
        let louder = self.volume.is_some_and(|v| v != volume);
        self.volume = Some(volume);
        if louder && !opened {
            self.volume_until = now + 1.2;
        }
        let pointer = ctx.input(|i| i.pointer.hover_pos());
        if self.woken(ctx, pointer) || opened || louder {
            self.moved_at = now;
        }
        let asleep = !preview::keeps_controls() && now - self.moved_at > Self::AFTER;
        if asleep && !self.asleep {
            self.stopped = pointer;
        }
        self.asleep = asleep;
        let to = asleep as u8 as f32;
        if opened {
            self.away = Spring::at(to);
        }
        if self.away.pull(to, 260.0, 32.0, dt.clamp(0.0, 0.1)) {
            ctx.request_repaint();
        }
        if asleep {
            ctx.set_cursor_icon(CursorIcon::None);
        } else {
            let left = Self::AFTER + 0.02 - (now - self.moved_at);
            ctx.request_repaint_after(Duration::from_secs_f64(left.max(0.02)));
        }
    }

    /// Whether the pointer brings the controls up, or keeps them there.
    fn woken(&mut self, ctx: &egui::Context, pointer: Option<Pos2>) -> bool {
        let (moved, down) = ctx.input(|i| (i.pointer.delta() != Vec2::ZERO, i.pointer.any_down()));
        if !self.asleep {
            return moved || down || std::mem::take(&mut self.held);
        }
        // Not by a nudge of the table.
        down || match (self.stopped, pointer) {
            (Some(a), Some(b)) => a.distance(b) >= 3.0,
            (None, p) => p.is_some(),
            _ => false,
        }
    }
}
