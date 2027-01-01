//! The window once signed in: the sidebar, the page under its top row, the column beside it and the
//! player bar, which all lie on the frame.

use crate::ui::{
    glass,
    layout::Places,
    prelude::*,
    preview,
    surface::{Backdrop, paint_frame, panel, panel_edge},
    window::{drag_zone, window_buttons},
};

/// What the page on screen lets the rest of the window know.
#[derive(Default)]
pub struct PageState {
    /// How far this page scrolls before its top row needs a background. (Pages with a picture up
    /// there set it.)
    pub clear_top: f32,
    /// Where the part of this page ends that stands still at its left while the rest scrolls.
    pub still: f32,
    /// The column beside the page has room for "Jump back in".
    pub column_jumps: bool,
    /// Heading of the shelf about to be drawn, if it scrolls (see `rail_head`).
    pub rail: Option<(Rect, Id)>,
}

impl App {
    /// Everything but the full-screen player and signing in.
    pub fn shell(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let full = ui.max_rect();
        let at = Places::of(full, self.folded(), self.has_column(), glass::on());
        paint_frame(ui, full);
        drag_zone(ui, Rect::from_min_size(full.min, vec2(full.width(), GAP + TOP_H)), "drag-frame");
        let top_row = Rect::from_min_size(at.page.min, vec2(at.page.width(), TOP_H));
        let covered = ctx.input(|i| i.pointer.hover_pos()).is_some_and(|p| top_row.contains(p));
        let scrolling = self.watch_pointer(&ctx, covered);

        self.watch_local();
        let sides = || at.panels.into_iter().flatten();
        sides().for_each(|r| panel(ui, r));
        self.sidebar(ui, at.side);
        self.page.column_jumps = false;
        if let Some(r) = at.column {
            self.column(ui, r);
        }
        sides().for_each(|r| panel_edge(ui, r));
        let over = self.draw_page(ui, at.page, full);
        self.player_bar(ui, at.bar);
        // At the end of the column's heading, or of the page's top row if there's no column.
        let right = at.column.map_or(at.page.right(), |r| r.right()) - 12.0;
        let rest = if over && at.column.is_none() { TEXT } else { tone().dim };
        let right = pos2(right, full.top() + TOP_LINE);
        if !self.welcome(&ctx, right) {
            window_buttons(ui, right.x, right.y, rest, tone().raised);
        }
        self.ask_liked(scrolling);
        self.show_toasts(&ctx, at.page);
    }

    /// Hover effects pause while the wheel moves content, while something is dragged, and while the
    /// pointer is on something that covers what's below (see `hover_ok`). Returns whether the wheel
    /// is moving content.
    pub fn watch_pointer(&mut self, ctx: &egui::Context, covered: bool) -> bool {
        // Touchpads can send a trickle of tiny scroll events while fingers rest on them, so only
        // real movement counts, and moving the pointer brings hover back at once.
        let (now, scrolled, moved) = ctx.input(|i| {
            let scrolled = i.smooth_scroll_delta.length() > 1.0;
            (i.time, scrolled, i.pointer.delta() != Vec2::ZERO)
        });
        if scrolled {
            self.last_scroll = now;
        } else if moved {
            self.last_scroll = f64::NEG_INFINITY;
        }
        let scrolling = now - self.last_scroll < 0.15;
        pause_hover(ctx, scrolling || covered || ctx.dragged_id().is_some());
        if scrolling {
            ctx.request_repaint_after(Duration::from_millis(160));
        }
        scrolling
    }

    /// The page: a panel whose content scrolls under its top row. Returns whether that row is over
    /// a picture.
    fn draw_page(&mut self, ui: &mut Ui, page: Rect, full: Rect) -> bool {
        panel(ui, page);
        // Very wide pages keep their content together in the middle.
        let side = if page.width() < 640.0 { 20.0 } else { 30.0 };
        let w = (page.width() - 2.0 * side).min(PAGE_MAX).floor();
        let left = (page.center().x - w / 2.0).round();
        (self.page.clear_top, self.page.still) = (0.0, 0.0);

        let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(page).id_salt("page"));
        inner.set_clip_rect(page);
        let mut area = egui::ScrollArea::vertical()
            .id_salt(format!("{:?}", self.nav.route))
            .auto_shrink([false, false])
            .scroll_bar_rect(Rect::from_min_max(page.min + vec2(0.0, TOP_H), page.max - vec2(0.0, 14.0)));
        if let Some(y) = preview::scroll() {
            area = area.vertical_scroll_offset(y);
        }
        let out = area.show(&mut inner, |ui| {
            let r = Rect::from_min_size(pos2(left, ui.cursor().top() + TOP_H + 6.0), vec2(w, f32::INFINITY));
            inside(ui, r, |ui| {
                ui.set_width(w);
                self.page_content(ui);
            });
            if self.nav.route != Route::Lyrics {
                ui.add_space(PAGE_END - ui.spacing().item_spacing.y);
            }
        });
        let scrolled = out.state.clamped_offset().y;
        if self.page.clear_top > 0.0 {
            // A picture reaches the page's corners.
            round_corners(ui.painter(), page, R_PAGE as f32, Backdrop::Frame(full));
        }
        let solid = smooth((scrolled - self.page.clear_top) / 20.0);
        self.top_row(ui, page, left..=left + w, solid);
        panel_edge(ui, page);
        self.over_picture(solid)
    }

    fn page_content(&mut self, ui: &mut Ui) {
        match self.nav.route.clone() {
            Route::Home => self.page_home(ui),
            Route::Settings => self.page_settings(ui),
            Route::Lyrics => self.page_lyrics(ui),
            Route::Library(kind) => self.page_library(ui, kind),
            Route::Local => self.page_local(ui),
            Route::Queue => self.page_queue(ui),
            Route::History => self.page_history(ui),
            Route::Search => self.page_search(ui),
            Route::Artist(id) => self.page_artist(ui, &id),
            r @ (Route::Liked | Route::Playlist(_) | Route::Album(_)) => {
                self.page_collection(ui, &r.key().unwrap_or_default())
            }
        }
    }

    /// Show or hide what plays next: a column of its own, or without room for that, the queue page.
    pub fn toggle_next(&mut self) {
        if self.nav.route == Route::Queue {
            self.acts.push(Act::Back);
        } else if self.fit == Fit::Slim {
            self.open(Route::Queue);
        } else {
            self.show_queue = !self.show_queue;
        }
    }
}
