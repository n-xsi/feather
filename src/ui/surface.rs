//! The window's frame and the panels on it, solid or glass.

use super::{glass, prelude::*, stage::Field};
use egui::{
    TextureId,
    epaint::{Vertex, WHITE_UV},
};

/// For things that fade into what's behind them
#[derive(Clone, Copy)]
pub enum Backdrop {
    Flat(Color32),
    /// The frame, with the window's rect
    Frame(Rect),
    /// A glass panel, with the window's rect
    Glass(Rect),
    /// Full screen's moving colours
    Field(Field),
}

impl Backdrop {
    /// For the page and other panels
    pub fn panel(ctx: &egui::Context) -> Self {
        if glass::on() { Backdrop::Glass(ctx.content_rect()) } else { Backdrop::Flat(tone().page) }
    }

    /// For the sidebar and column, which are only panels with glass
    pub fn side(ctx: &egui::Context) -> Self {
        let full = ctx.content_rect();
        if glass::on() { Backdrop::Glass(full) } else { Backdrop::Frame(full) }
    }

    pub fn at(&self, p: Pos2) -> Color32 {
        match self {
            Backdrop::Flat(c) => *c,
            Backdrop::Frame(full) => frame_at(*full, p),
            Backdrop::Glass(full) => glass::at(*full, p),
            Backdrop::Field(f) => f.at(p),
        }
    }

    pub fn texture(&self) -> TextureId {
        let picture = match self {
            Backdrop::Glass(_) => glass::texture(true),
            Backdrop::Frame(_) => glass::texture(false),
            _ => None,
        };
        picture.unwrap_or_default()
    }

    pub fn vertex(&self, pos: Pos2, alpha: f32) -> Vertex {
        match self {
            Backdrop::Glass(full) => glass::vertex(*full, pos, true, alpha),
            Backdrop::Frame(full) if glass::on() => glass::vertex(*full, pos, false, alpha),
            _ => Vertex { pos, uv: WHITE_UV, color: self.at(pos).gamma_multiply(alpha) },
        }
    }
}

pub fn paint_frame(ui: &Ui, full: Rect) {
    let back = Backdrop::Frame(full);
    let mut m = egui::Mesh::with_texture(back.texture());
    m.vertices.extend(
        [full.left_top(), full.right_top(), full.left_bottom(), full.right_bottom()].map(|c| back.vertex(c, 1.0)),
    );
    m.add_triangle(0, 1, 2);
    m.add_triangle(1, 3, 2);
    ui.painter().add(m);
}

/// Finish it with `panel_edge`.
pub fn panel(ui: &Ui, r: Rect) {
    if glass::on() {
        glass::pane(ui.painter(), ui.ctx().content_rect(), r, R_PAGE as f32, 1.0);
    } else {
        ui.painter().rect_filled(r, R_PAGE, tone().page);
    }
}

/// Goes over whatever reaches the edge.
pub fn panel_edge(ui: &Ui, r: Rect) {
    if glass::on() {
        glass::line(ui.painter(), r, R_PAGE as f32);
    }
}

/// Covers what has scrolled under the top row.
pub fn panel_top(ui: &Ui, panel: Rect, h: f32, solid: f32) {
    let top = Rect::from_min_size(panel.min, vec2(panel.width(), h));
    if glass::on() {
        let p = ui.painter().with_clip_rect(top.intersect(ui.clip_rect()));
        glass::pane(&p, ui.ctx().content_rect(), panel, R_PAGE as f32, solid);
    } else {
        let round = CornerRadius { nw: R_PAGE, ne: R_PAGE, sw: 0, se: 0 };
        ui.painter().rect_filled(top, round, tone().page.gamma_multiply(solid));
    }
}

/// Glass only. Makes a button or field stand out.
pub fn edge(ui: &Ui, r: Rect, round: u8) {
    if glass::on() {
        glass::line(ui.painter(), r, round as f32);
    }
}
