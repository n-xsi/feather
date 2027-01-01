use super::{
    PIN,
    lane::lane_galley,
    mostly_rtl,
    rows::{Row, RowKind, row_at, rows_of},
};
use crate::{
    spotify::{Lane, LyricLine},
    ui::{prelude::*, surface::Backdrop},
};
use std::cell::OnceCell;

/// Scale of the current line
const GROW: f32 = 1.08;
/// Lines start early, so they're in place when they're sung.
const LEAD_MS: u64 = 250;
/// Follows the song again this long after scrolling by hand.
const BROWSE_SECS: f64 = 3.0;

pub struct Sheet {
    made_for: Form,
    pub(super) rows: Vec<Row>,
    /// The current row
    pub(super) cur: usize,
    drawn_at: f64,
    /// Scrolled by hand: how far, and until when
    browse: f32,
    pub(super) browse_until: f64,
    /// Still moving
    pub(super) busy: bool,
}

/// A new sheet is made when any of this changes.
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

/// Same for all rows in a frame
pub struct View<'a> {
    pub lines: &'a [LyricLine],
    pub area: Rect,
    pub backdrop: Backdrop,
    /// Lines can be clicked
    pub live: bool,
    pub playing: bool,
    /// Lines start on the right
    pub rtl: bool,
    /// Text size, how much larger it's laid out, and the result
    pub size: f32,
    pub over: f32,
    em: f32,
    pub now: f64,
    /// None if it wasn't on screen before. Everything starts in place then.
    pub dt: Option<f32>,
    /// Song position in ms
    pub clock: f64,
    /// The font atlas. Copying it is slow, so only when needed.
    pub atlas: OnceCell<egui::ColorImage>,
}

pub struct Laid<'a> {
    /// Empty for a pause
    pub voices: Vec<Voice<'a>>,
    /// Shown size / laid out size
    pub scale: f32,
    /// From the first row
    top: f32,
    pub h: f32,
}

/// The main voice, or the backing vocals under it
pub struct Voice<'a> {
    pub lane: &'a Lane,
    pub galley: Arc<Galley>,
    /// Text size, and the distance from the top of the line
    pub em: f32,
    pub y: f32,
    /// Brightness next to the main voice
    pub gain: f32,
}

impl App {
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
        let (clock, playing) = (self.clock.ms(), self.pb.playing);
        let (uri, serial) = (self.lyrics.asked_for.clone(), self.lyrics.serial);
        let form = Form { uri, serial, width: area.width(), size, ppp };
        // no animation when coming back, or for better lyrics of the same song
        let old = self.lyrics.sheet.take().filter(|s| s.made_for.is(&form));
        let mut sheet = old.unwrap_or_else(|| Sheet::new(form, lines));

        let dt = (now - sheet.drawn_at <= 1.0).then_some((now - sheet.drawn_at) as f32);
        sheet.drawn_at = now;
        // laid out larger and scaled down. Letters that move less than a pixel per frame would
        // flicker between sharp and soft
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
            clock,
            atlas: OnceCell::new(),
        };
        if let Some(ms) = sheet.show(ui, &view) {
            self.seek_to(ms);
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
    fn new(made_for: Form, lines: &[LyricLine]) -> Self {
        Sheet {
            made_for,
            rows: rows_of(lines),
            cur: usize::MAX,
            drawn_at: f64::MIN,
            browse: 0.0,
            browse_until: 0.0,
            busy: false,
        }
    }

    /// Returns where to jump if a line was clicked.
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

    /// By hand. Returns how far the wheel turned.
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

    fn lay_out<'a>(&mut self, ui: &Ui, v: &View<'a>) -> Vec<Laid<'a>> {
        let pos = v.clock as u64;
        let mut top = 0.0;
        let mut out = Vec::with_capacity(self.rows.len());
        for (i, r) in self.rows.iter_mut().enumerate() {
            let on = match r.kind {
                // lines can overlap, both are lit then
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

    fn settle(&mut self, v: &View, laid: &[Laid], moved: bool, wheel: f32) {
        let middle = |i: usize| laid[i].top + laid[i].h / 2.0;
        let cur = middle(self.cur);
        // stop at the first and last line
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
                // follow the wheel right away, the springs do the rest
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

/// Also returns the height.
fn voices_of<'a>(ui: &Ui, v: &View, line: &'a LyricLine) -> (Vec<Voice<'a>>, f32) {
    // the second singer is on the other side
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
