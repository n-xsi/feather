//! Where the parts of the window lie, and how much of them fits.

use super::theme::{COLUMN_W, GAP, PLAYER_H, SIDEBAR_RAIL, SIDEBAR_W};
use eframe::egui::{Rect, pos2, vec2};

/// How much of the layout fits the window's width.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Fit {
    /// The sidebar, the page, and the column beside it.
    #[default]
    Full,
    /// The sidebar is folded to its rail, whatever the user chose.
    Rail,
    /// As `Rail`, and without the column.
    Slim,
}

impl Fit {
    pub fn of(width: f32) -> Self {
        // Without these the page would shrink to nothing.
        if width < 860.0 {
            Fit::Slim
        } else if width < 1120.0 {
            Fit::Rail
        } else {
            Fit::Full
        }
    }
}

/// Where the parts of the window lie: the page and the player bar are panels on the frame, the
/// sidebar and the column are on the frame itself, or on panels of their own if those are glass.
pub struct Places {
    pub side: Rect,
    pub page: Rect,
    pub column: Option<Rect>,
    pub bar: Rect,
    /// The panels of the sidebar and the column.
    pub panels: [Option<Rect>; 2],
}

impl Places {
    pub fn of(full: Rect, folded: bool, column: bool, glass: bool) -> Self {
        // Very wide windows give the sides a little more.
        let wide = ((full.width() - 1440.0) / 700.0).clamp(0.0, 1.0);
        let side_w = if folded { SIDEBAR_RAIL } else { (SIDEBAR_W + 32.0 * wide).round() };
        let column_w = if column { (COLUMN_W + 48.0 * wide).round() } else { GAP };
        let bar =
            Rect::from_min_max(pos2(full.left() + GAP, full.bottom() - GAP - PLAYER_H), full.max - vec2(GAP, GAP));
        let bottom = bar.top() - GAP;
        // Panels have the frame around them, and what's on them some room at their foot.
        let (gap, foot) = if glass { (GAP, 10.0) } else { (0.0, 0.0) };
        let left = full.left() + side_w + 2.0 * gap;
        let right = full.right() - column_w - if column { gap } else { 0.0 };
        let page = Rect::from_min_max(pos2(left, full.top() + GAP), pos2(right, bottom));
        let side = Rect::from_min_max(pos2(full.left() + gap, full.top()), pos2(left - gap, bottom - foot));
        // (The column has a little more room at its right, for the window's edge. A panel needs less.)
        let end = full.right() - gap * 0.6;
        let column = column.then(|| Rect::from_min_max(pos2(right + gap, full.top()), pos2(end, bottom - foot)));
        let panel = |r: Rect, right: f32| Rect::from_min_max(pos2(r.left(), page.top()), pos2(right, bottom));
        let panels = [Some(panel(side, side.right())), column.map(|r| panel(r, full.right() - gap))];
        Places { side, page, column, bar, panels: panels.map(|r| r.filter(|_| glass)) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::Pos2;

    /// Whatever the width, the page keeps enough room to be used.
    #[test]
    fn the_page_always_has_room() {
        for w in (480..2600).step_by(10) {
            let w = w as f32;
            let fit = Fit::of(w);
            let full = Rect::from_min_size(Pos2::ZERO, vec2(w, 720.0));
            for (glass, least) in [(false, 400.0), (true, 380.0)] {
                let page = Places::of(full, fit != Fit::Full, fit != Fit::Slim, glass).page.width();
                assert!(page >= least, "{page} left at {w}");
            }
        }
    }
}
