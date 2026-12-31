//! Lyrics with times: the sheet follows the song, and can be scrolled by hand.

use super::{
    PIN,
    lane::lane_galley,
    mostly_rtl,
    rows::{Row, RowKind, row_at, rows_of},
};
use crate::{
    spotify::{Lane, LyricLine},
    ui::{prelude::*, stage::Backdrop},
};
use std::cell::OnceCell;

/// How much larger the current line is than the others.
const GROW: f32 = 1.08;
/// Lines light up a little before they're sung, to have moved into place by then.
const LEAD_MS: u64 = 250;
/// After scrolling by hand, it goes back to following the song after this many seconds.
const BROWSE_SECS: f64 = 3.0;

/// The sheet's state between frames.
pub struct Sheet {
    made_for: Form,
    pub(super) rows: Vec<Row>,
    /// The current row.
    pub(super) cur: usize,
    /// When it was last drawn, and where the song was (see `tick`).
    drawn_at: f64,
    clock: f64,
    /// Moved by hand: how far, and until when.
    browse: f32,
    pub(super) browse_until: f64,
    /// Something is still moving.
    pub(super) busy: bool,
}

/// What a sheet is made for: other words, or another size, take a new one.
struct Form {
    uri: String,
    serial: u64,
    width: f32,
    size: f32,
    ppp: f32,
}

impl Form {
    fn is(&self, o: &Form) -> bool {
        let same = (&self.uri, self.serial) == (&o.uri, o.serial) && (self.size, self.ppp) == (o.size, o.ppp);
        same && (self.width - o.width).abs() < 0.5
    }
}

/// What the rows have in common in a frame.
pub struct View<'a> {
    pub lines: &'a [LyricLine],
    pub area: Rect,
    pub backdrop: Backdrop,
    /// Lines can be clicked to jump there.
    pub live: bool,
    pub playing: bool,
    /// The song's lines start on the right.
    pub rtl: bool,
    /// The size of its text, how much larger than that it's laid out, and the size that makes.
    pub size: f32,
    pub over: f32,
    em: f32,
    pub now: f64,
    /// Seconds since the last frame. None if the sheet wasn't on screen just before: everything
    /// starts in place then.
    pub dt: Option<f32>,
    /// Where the song is, in ms.
    pub clock: f64,
    /// The font atlas's image, once something needs it (copying it takes a while).
    pub atlas: OnceCell<egui::ColorImage>,
}

/// A row as it's laid out in a frame.
pub struct Laid<'a> {
    /// The voices of a line. A pause has none.
    pub voices: Vec<Voice<'a>>,
    /// The size they're shown at, next to the one they're laid out at.
    pub scale: f32,
    /// Where it starts, from the first row, and how high it is.
    top: f32,
    pub h: f32,
}

/// What one voice sings of a line: the main one, or the backing vocals under it.
pub struct Voice<'a> {
    pub lane: &'a Lane,
    pub galley: Arc<Galley>,
    /// Its text size, and its top below that of the line, as laid out.
    pub em: f32,
    pub y: f32,
    /// How bright it is, next to the main one.
    pub gain: f32,
}

impl App {
    /// Lines can be clicked to jump there if `live`.
    pub(super) fn timed_sheet(
        &mut self,
        ui: &mut Ui,
        area: Rect,
        lines: &[LyricLine],
        size: f32,
        backdrop: Backdrop,
        live: bool,
    ) {
        let (ppp, now) = (ui.ctx().pixels_per_point(), ui.input(|i| i.time));
        let (song_at, playing) = (self.pb.position_exact(), self.pb.playing);
        let (uri, serial) = (self.lyrics.asked_for.clone(), self.lyrics.serial);
        let form = Form { uri, serial, width: area.width(), size, ppp };
        // Coming back to it, or to other words of the same song, starts in place.
        let old = self.lyrics.sheet.take().filter(|s| s.made_for.is(&form));
        let mut sheet = old.unwrap_or_else(|| Sheet::new(form, lines, song_at));

        let dt = sheet.keep_time(now, song_at, playing);
        // The text is laid out larger than it's shown, and shrunk: letters that move by less than a
        // pixel a frame would flicker between sharp and soft otherwise.
        let over = (130.0 / (size * GROW * ppp)).clamp(1.0, 2.0);
        let view = View {
            lines,
            area,
            backdrop,
            live,
            playing,
            rtl: mostly_rtl(lines.iter().map(|l| l.main.text.as_str())),
            size,
            over,
            em: size * GROW * over,
            now,
            dt,
            clock: sheet.clock,
            atlas: OnceCell::new(),
        };
        if let Some(ms) = sheet.show(ui, &view) {
            self.cmd(Cmd::Seek(ms));
        }
        if sheet.busy {
            ui.ctx().request_repaint();
        } else if playing {
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        }
        self.lyrics.sheet = Some(sheet);
    }
}

impl Sheet {
    fn new(made_for: Form, lines: &[LyricLine], clock: f64) -> Self {
        Sheet {
            made_for,
            rows: rows_of(lines),
            cur: usize::MAX,
            drawn_at: f64::MIN,
            clock,
            browse: 0.0,
            browse_until: 0.0,
            busy: false,
        }
    }

    /// Moves its clock on to this frame. Returns the seconds since the last one (see `View::dt`).
    fn keep_time(&mut self, now: f64, song_at: f64, playing: bool) -> Option<f32> {
        let dt = (now - self.drawn_at <= 1.0).then_some((now - self.drawn_at) as f32);
        self.drawn_at = now;
        self.clock = dt.map_or(song_at, |dt| tick(self.clock, song_at, dt as f64, playing));
        dt
    }

    /// Moves everything on to this frame, and draws it. Returns where in the song to go, if a line
    /// was clicked.
    fn show(&mut self, ui: &mut Ui, v: &View) -> Option<u64> {
        self.busy = false;
        let cur = row_at(&self.rows, v.lines, v.clock as u64 + LEAD_MS);
        let moved = std::mem::replace(&mut self.cur, cur) != cur;
        let wheel = self.scroll(ui, v);
        let laid = self.lay_out(ui, v);
        self.settle(v, &laid, moved, wheel);
        let picked = self.paint(ui, v, &laid);
        if picked.is_some() {
            self.browse_until = 0.0;
        }
        picked
    }

    /// Scrolling by hand. Returns how far the wheel turned.
    fn scroll(&mut self, ui: &Ui, v: &View) -> f32 {
        let over = ui.ctx().pointer_hover_pos().is_some_and(|p| v.area.contains(p));
        let wheel = if over { ui.input(|i| i.smooth_scroll_delta.y) } else { 0.0 };
        if wheel != 0.0 {
            self.browse += wheel;
            self.browse_until = v.now + BROWSE_SECS;
        }
        let left = self.browse_until - v.now;
        if left > 0.0 {
            ui.ctx().request_repaint_after(Duration::from_secs_f64(left.max(0.02)));
        } else {
            self.browse = 0.0;
        }
        wheel
    }

    /// Works out how lit each row is, then its size, then where it belongs.
    fn lay_out<'a>(&mut self, ui: &Ui, v: &View<'a>) -> Vec<Laid<'a>> {
        let pos = v.clock as u64;
        let mut top = 0.0;
        let mut out = Vec::with_capacity(self.rows.len());
        for (i, r) in self.rows.iter_mut().enumerate() {
            let on = match r.kind {
                // Lines can overlap: both are lit until the first one ends.
                RowKind::Line(x) => i == self.cur || (i < self.cur && i + 3 > self.cur && v.lines[x].end > pos),
                RowKind::Break { end, .. } => i == self.cur && pos + LEAD_MS < end,
            };
            let to = on as u8 as f32;
            match v.dt {
                Some(dt) => self.busy |= r.act.pull(to, 150.0, 25.0, dt),
                None => r.act = Spring::at(to),
            }
            let (voices, scale, h) = match r.kind {
                RowKind::Line(x) => {
                    let (voices, h) = voices_of(ui, v, &v.lines[x]);
                    let scale = egui::lerp(1.0 / GROW..=1.0, r.act.x) / v.over;
                    (voices, scale, h * scale + v.size * 0.62)
                }
                RowKind::Break { .. } => (Vec::new(), 1.0, r.act.x * v.size * 1.7),
            };
            out.push(Laid { voices, scale, top, h });
            top += h;
        }
        out
    }

    /// Moves the rows towards where they belong, with the current one at its place in the sheet.
    fn settle(&mut self, v: &View, laid: &[Laid], moved: bool, wheel: f32) {
        let middle = |i: usize| laid[i].top + laid[i].h / 2.0;
        let cur = middle(self.cur);
        // By hand, it goes no further than its ends.
        self.browse = self.browse.clamp(cur - middle(laid.len() - 1), cur - middle(0));
        let shift = v.area.height() * PIN - cur + self.browse;
        let browsing = self.browse_until > v.now;
        for (i, r) in self.rows.iter_mut().enumerate() {
            let goal = laid[i].top + shift;
            let Some(dt) = v.dt else {
                r.goal = goal;
                r.y = Spring::at(goal);
                continue;
            };
            if browsing {
                // Follow the wheel exactly; what's left of other movement settles on top of it.
                r.y.x += wheel;
                r.goal += wheel;
                r.hold = 0.0;
            } else if moved {
                let behind = (i as f32 - self.cur as f32 + 1.0).clamp(0.0, 7.0);
                r.hold = v.now + behind as f64 * 0.04;
            }
            if v.now >= r.hold {
                r.goal = goal;
            }
            self.busy |= r.y.pull(r.goal, 180.0, 24.0, dt) || v.now < r.hold;
        }
    }
}

/// Lays out what's sung in a line. Returns that, and how high it is.
fn voices_of<'a>(ui: &Ui, v: &View, line: &'a LyricLine) -> (Vec<Voice<'a>>, f32) {
    // A second singer is always across from the first.
    let right = v.rtl != line.second;
    let lay_out = |lane: &'a Lane, em: f32, y: f32, gain: f32| {
        let galley = lane_galley(ui, &lane.text, &heavy(em), v.area.width() * v.over, right);
        Voice { lane, galley, em, y, gain }
    };
    let main = lay_out(&line.main, v.em, 0.0, 1.0);
    let mut h = main.galley.size().y;
    let mut voices = vec![main];
    if let Some(back) = &line.back {
        let back = lay_out(back, v.em * 0.62, h + v.em * 0.1, 0.8);
        h += back.galley.size().y + v.em * 0.1;
        voices.push(back);
    }
    (voices, h)
}

/// The clock the lyrics move by. The player reports its position now and then, a little off from
/// where it was expected: this one makes up for that by running slightly faster or slower, so
/// nothing on screen jumps. Returns the next time, `dt` seconds after `clock` (both in ms).
fn tick(clock: f64, target: f64, dt: f64, playing: bool) -> f64 {
    let step = if playing { dt * 1000.0 } else { 0.0 };
    let off = target - (clock + step);
    // Someone jumped to another part of the song.
    if off.abs() > 400.0 {
        return target;
    }
    clock + (step + off * (1.0 - (-dt * 3.0).exp())).clamp(step * 0.6, step * 1.6)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_clock_makes_up_for_small_errors_smoothly() {
        // The player says it's 80 ms behind, then 90 ms ahead, of what was expected.
        let (mut clock, mut real) = (10_000.0, 9_920.0);
        for i in 0..600 {
            if i == 300 {
                real += 90.0;
            }
            real += 8.0;
            let next = tick(clock, real, 0.008, true);
            assert!((4.0..14.0).contains(&(next - clock)), "step {}", next - clock);
            clock = next;
        }
        assert!((clock - real).abs() < 2.0);
        // Seeking is immediate, and nothing moves while paused.
        assert_eq!(tick(clock, 60_000.0, 0.008, true), 60_000.0);
        assert_eq!(tick(5000.0, 5060.0, 0.008, false), 5000.0);
    }
}
