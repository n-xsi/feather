use crate::ui::{
    glass,
    layout::Places,
    prelude::*,
    preview,
    surface::{Backdrop, paint_frame, panel, panel_edge},
    window::{drag_zone, window_buttons},
};

/// What a page tells the rest of the window
#[derive(Default)]
pub struct PageState {
    /// How far to scroll before the top row needs a background, for pages with a picture up there
    pub clear_top: f32,
    /// Right edge of the part that doesn't scroll
    pub still: f32,
    /// "Jump back in" is in the column
    pub column_jumps: bool,
    /// Heading of the next shelf, if it scrolls. See `rail_head`.
    pub rail: Option<(Rect, Id)>,
}

impl App {
    /// Everything but full screen and sign-in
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
        // over the column, or in the top row if there's none
        let right = at.column.map_or(at.page.right(), |r| r.right()) - 12.0;
        let rest = if over && at.column.is_none() { TEXT } else { tone().dim };
        let right = pos2(right, full.top() + TOP_LINE);
        if !self.welcome(&ctx, right) {
            window_buttons(ui, right.x, right.y, rest, tone().raised);
        }
        self.ask_liked(scrolling);
        self.show_toasts(&ctx, at.page);
    }

    /// No hover effects while scrolling or dragging, or under a menu (see `hover_ok`). Returns
    /// whether the wheel is moving something.
    pub fn watch_pointer(&mut self, ctx: &egui::Context, covered: bool) -> bool {
        // touchpads send tiny scroll events while fingers just rest on them, those don't count.
        // Moving the pointer brings hover back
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

    /// Returns whether the top row is over a picture.
    fn draw_page(&mut self, ui: &mut Ui, page: Rect, full: Rect) -> bool {
        panel(ui, page);
        // very wide pages keep their content in the middle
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
            // a picture covers the corners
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
            Route::Profile => self.page_profile(ui),
            Route::Search => self.page_search(ui),
            Route::Artist(id) => self.page_artist(ui, &id),
            r @ (Route::Liked | Route::Playlist(_) | Route::Album(_)) => {
                self.page_collection(ui, &r.key().unwrap_or_default())
            }
        }
    }

    /// Opens the queue page if there's no room for the column.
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
