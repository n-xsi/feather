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
/// sidebar and the column are on the frame itself.
pub struct Places {
    pub side: Rect,
    pub page: Rect,
    pub column: Option<Rect>,
    pub bar: Rect,
}

impl Places {
    pub fn of(full: Rect, folded: bool, column: bool) -> Self {
        // Very wide windows give the sides a little more.
        let wide = ((full.width() - 1440.0) / 700.0).clamp(0.0, 1.0);
        let side_w = if folded { SIDEBAR_RAIL } else { (SIDEBAR_W + 32.0 * wide).round() };
        let column_w = if column { (COLUMN_W + 48.0 * wide).round() } else { GAP };
        let bar =
            Rect::from_min_max(pos2(full.left() + GAP, full.bottom() - GAP - PLAYER_H), full.max - vec2(GAP, GAP));
        let bottom = bar.top() - GAP;
        let page =
            Rect::from_min_max(pos2(full.left() + side_w, full.top() + GAP), pos2(full.right() - column_w, bottom));
        Places {
            side: Rect::from_min_max(full.min, pos2(page.left(), bottom)),
            page,
            column: column.then(|| Rect::from_min_max(pos2(page.right(), full.top()), pos2(full.right(), bottom))),
            bar,
        }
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
            let page = Places::of(full, fit != Fit::Full, fit != Fit::Slim).page.width();
            assert!(page >= 400.0, "{page} left at {w}");
        }
    }
}
