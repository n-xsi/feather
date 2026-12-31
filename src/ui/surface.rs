//! What everything lies on: the window's frame and the panels on it, solid or glass.

use super::{glass, prelude::*, stage::Field};
use egui::{
    TextureId,
    epaint::{Vertex, WHITE_UV},
};

/// What lies behind something that fades into it, or is mixed with it.
#[derive(Clone, Copy)]
pub enum Backdrop {
    Flat(Color32),
    /// The frame of a window that fills this rect.
    Frame(Rect),
    /// A glass panel in a window that fills this rect.
    Glass(Rect),
    /// The full-screen player's moving colours.
    Field(Field),
}

impl Backdrop {
    /// The page's, and that of the other panels.
    pub fn panel(ctx: &egui::Context) -> Self {
        if glass::on() { Backdrop::Glass(ctx.content_rect()) } else { Backdrop::Flat(tone().page) }
    }

    /// That of the sidebar and the column: they're panels too, but only of glass.
    pub fn side(ctx: &egui::Context) -> Self {
        let full = ctx.content_rect();
        if glass::on() { Backdrop::Glass(full) } else { Backdrop::Frame(full) }
    }

    /// Its colour at a point.
    pub fn at(&self, p: Pos2) -> Color32 {
        match self {
            Backdrop::Flat(c) => *c,
            Backdrop::Frame(full) => frame_at(*full, p),
            Backdrop::Glass(full) => glass::at(*full, p),
            Backdrop::Field(f) => f.at(p),
        }
    }

    /// The texture that a mesh of it needs.
    pub fn texture(&self) -> TextureId {
        let picture = match self {
            Backdrop::Glass(_) => glass::texture(true),
            Backdrop::Frame(_) => glass::texture(false),
            _ => None,
        };
        picture.unwrap_or_default()
    }

    /// A corner of such a mesh, `alpha` strong.
    pub fn vertex(&self, pos: Pos2, alpha: f32) -> Vertex {
        match self {
            Backdrop::Glass(full) => glass::vertex(*full, pos, true, alpha),
            Backdrop::Frame(full) if glass::on() => glass::vertex(*full, pos, false, alpha),
            _ => Vertex { pos, uv: WHITE_UV, color: self.at(pos).gamma_multiply(alpha) },
        }
    }
}

/// What everything in the window lies on.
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

/// A panel on the frame, like the page. `panel_edge` finishes it.
pub fn panel(ui: &Ui, r: Rect) {
    if glass::on() {
        glass::pane(ui.painter(), ui.ctx().content_rect(), r, R_PAGE as f32, 1.0);
    } else {
        ui.painter().rect_filled(r, R_PAGE, tone().page);
    }
}

/// The edge of a panel, over whatever reaches it.
pub fn panel_edge(ui: &Ui, r: Rect) {
    if glass::on() {
        glass::line(ui.painter(), r, R_PAGE as f32);
    }
}

/// The top of a panel again, over what has scrolled under it. `solid` is how much it covers.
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

/// What makes a button or a field stand out from glass, once it's filled.
pub fn edge(ui: &Ui, r: Rect, round: u8) {
    if glass::on() {
        glass::line(ui.painter(), r, round as f32);
    }
}
