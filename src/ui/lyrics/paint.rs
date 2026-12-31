//! How the rows look: lit while they're sung, and dimmer and more blurred the further they are
//! from that.

use super::{
    PIN,
    lane::{Light, paint_lane},
    rows::{Row, RowKind},
    sheet::{Laid, Sheet, View, Voice},
};
use crate::ui::{prelude::*, soft_text::SoftText};

impl Sheet {
    /// Paints every row that's in view. Returns when the line starts that was clicked, if one was.
    pub(super) fn paint(&mut self, ui: &mut Ui, v: &View, laid: &[Laid]) -> Option<u64> {
        let browsing = self.browse_until > v.now;
        let unit = v.size * 1.9;
        let mut picked = None;
        for (i, (r, l)) in self.rows.iter_mut().zip(laid).enumerate() {
            let top = v.area.top() + r.y.x;
            if top > v.area.bottom() + unit || top + l.h < v.area.top() - unit {
                r.soft = [None, None];
                continue;
            }
            // Rows fade out towards the sheet's edges.
            let mid = top + l.h / 2.0;
            let rim = (mid - v.area.top()).min(v.area.bottom() - mid) - l.h * 0.4;
            let rim = smooth(rim / 60.0);
            let line = match r.kind {
                RowKind::Line(x) => &v.lines[x],
                RowKind::Break { start, end } => {
                    self.busy |= r.act.x > 0.0 && v.playing;
                    dots(ui, v, mid - v.size * 0.3, passed(v.clock, start, end), r.act.x * rim);
                    continue;
                }
            };
            let right = v.rtl != line.second;
            let origin = pos2(if right { v.area.right() } else { v.area.left() }, top);
            let g = &l.voices[0].galley;
            let bounds = Rect::from_min_size(origin + g.rect.min.to_vec2() * l.scale, g.size() * l.scale);
            let mut pointed = false;
            if v.live && rim > 0.2 {
                let resp = ui
                    .interact(bounds.expand(v.size * 0.15), Id::unique(("lyric", i)), Sense::click())
                    .on_hover_cursor(CursorIcon::PointingHand);
                pointed = resp.hovered();
                if resp.clicked() {
                    picked = Some(line.start);
                }
            }
            self.busy |= hover(r, v, pointed, browsing);

            let pin = v.area.height() * PIN;
            let away = ((mid - v.area.top() - pin).abs() - v.size * 0.6).max(0.0) / unit;
            let focus = Focus::of(r, away, i < self.cur, rim, v.backdrop.at(bounds.center()));
            for (voice, soft) in l.voices.iter().zip(&mut r.soft) {
                paint_voice(ui, v, voice, soft, origin, l.scale, &focus);
            }
            let last_word = l.voices.iter().filter_map(|voice| voice.lane.words.last()).map(|w| w.end + 700).max();
            self.busy |= v.playing && focus.act > 0.0 && last_word.is_some_and(|end| end > v.clock as u64);
        }
        picked
    }
}

/// Brightens a line under the pointer, and every line a little while they're scrolled by hand.
/// Returns whether it's still changing.
fn hover(r: &mut Row, v: &View, pointed: bool, browsing: bool) -> bool {
    let to = match (pointed, browsing) {
        (true, _) => 1.0,
        (_, true) => 0.8,
        _ => 0.0,
    };
    r.hover += (to - r.hover) * v.dt.map_or(1.0, |dt| 1.0 - (-dt * 12.0).exp());
    (to - r.hover).abs() > 0.01
}

/// How clearly a line is seen.
struct Focus {
    blur: f32,
    /// How bright it is where it hasn't been sung, and where it has.
    dim: f32,
    lit: f32,
    act: f32,
    /// Less than 1 near the sheet's edges.
    rim: f32,
    behind: Color32,
}

impl Focus {
    /// `away` is its distance from the current line, and `sung` whether it's before that. Lines
    /// further away are dimmer and more blurred, and those already sung dimmer than the ones to come.
    fn of(r: &Row, away: f32, sung: bool, rim: f32, behind: Color32) -> Self {
        let act = r.act.x.clamp(0.0, 1.0);
        let calm = (1.0 - act) * (1.0 - r.hover);
        let blur = (away.powf(0.6) * 0.95 * calm).min(SoftText::LEVELS);
        let rest = if sung { (0.42 - 0.035 * away).max(0.14) } else { (0.58 - 0.04 * away).max(0.2) };
        let rest = egui::lerp(rest..=0.8, r.hover);
        let dim = egui::lerp(rest..=0.4, act);
        Focus { blur, dim, lit: egui::lerp(dim..=1.0, act), act, rim, behind }
    }
}

/// Paints a voice at `origin`, the line's: its blurred copy, its sharp text, or something between.
fn paint_voice(ui: &Ui, v: &View, voice: &Voice, soft: &mut Option<SoftText>, origin: Pos2, scale: f32, focus: &Focus) {
    let Voice { lane, galley, em, y, gain } = voice;
    let at = origin + vec2(0.0, y * scale);
    let sharp = (1.0 - focus.blur).clamp(0.0, 1.0);
    if sharp < 1.0 {
        if soft.is_none() {
            let atlas = v.atlas.get_or_init(|| ui.fonts(|f| f.image()));
            // Half the screen's resolution is plenty for something blurred.
            *soft = SoftText::new(ui.ctx(), galley, *em, (v.over * 2.0).round() as usize, atlas);
        }
        if let Some(s) = soft {
            s.paint(ui.painter(), at, scale, focus.blur, focus.dim * gain * focus.rim);
        }
    }
    if sharp > 0.0 {
        // Solid colours mixed with what's behind: see-through letters would be brighter where
        // joined ones overlap.
        let mix = |a: f32| lerp_color(focus.behind, Color32::WHITE, a * gain).gamma_multiply(sharp * focus.rim);
        // A line without word times is lit as a whole.
        let dim = mix(if lane.words.is_empty() { focus.lit } else { focus.dim });
        let light = Light { dim, lit: mix(focus.lit), act: focus.act, pos: v.clock + 60.0 };
        paint_lane(ui, galley, lane, at, scale, *em, light);
    }
}

/// How much of a pause has passed by `clock`, 0..1, a moment before the singing starts again.
fn passed(clock: f64, start: u64, end: u64) -> f32 {
    let (start, end) = (start as f32, end as f32 - 600.0);
    ((clock as u64 as f32 - start) / (end - start).max(1.0)).clamp(0.0, 1.0)
}

/// Three dots for a pause in the singing: they light up one after another as it passes, and
/// breathe while they wait.
fn dots(ui: &Ui, v: &View, y: f32, done: f32, alpha: f32) {
    if alpha <= 0.01 {
        return;
    }
    let (x, dir) = if v.rtl { (v.area.right(), -1.0) } else { (v.area.left(), 1.0) };
    for k in 0..3 {
        let on = smooth(done * 3.0 - k as f32);
        let breath = 1.0 + 0.12 * ((v.now * 2.4 - k as f64 * 0.55).sin() as f32);
        let r = v.size * 0.155 * breath * egui::lerp(0.6..=1.0, alpha);
        let c = pos2(x, y) + vec2(dir * v.size * (0.2 + 0.52 * k as f32), 0.0);
        let a = egui::lerp(0.3..=1.0, on) * alpha;
        ui.painter().circle_filled(c, r, Color32::from_white_alpha((a * 255.0) as u8));
    }
}
