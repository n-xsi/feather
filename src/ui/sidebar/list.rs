//! The library in the sidebar.

use super::{LibItem, LibKind, LibSort, prefs::LibShow};
use crate::ui::{keybinds::Action, prelude::*};

impl App {
    /// The heading of the library, with its tools. On the rail: a way to unfold it.
    pub(super) fn side_list_head(&mut self, ui: &mut Ui, folded: bool) {
        let w = ui.available_width();
        if folded {
            // (A narrow window has no room for the whole sidebar.)
            if self.fit == Fit::Full {
                let (r, _) = ui.allocate_exact_size(vec2(w, 44.0), Sense::hover());
                let tip = self.keybinds.tip("Unfold the sidebar", Action::ToggleSidebar);
                let id = Id::unique("side-unfold");
                if icon_btn(ui, r.center(), 40.0, (ic::PANE_OPEN, 15.0), false, &tip, id).clicked() {
                    self.set_collapsed(false);
                }
            }
            ui.add_space(8.0);
            return;
        }
        ui.add_space(10.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, 34.0), Sense::hover());
        let cy = r.center().y;
        let title = if self.side.show == LibShow::All { "Your library" } else { self.side.show.label() };
        ui.painter().text(pos2(r.left() + 22.0, cy), Align2::LEFT_CENTER, title, semi(12.5), tone().faint);
        let more = more_btn(ui, pos2(r.right() - 26.0, cy), tone().faint, Id::unique("side-more"));
        egui::Popup::menu(&more).show(|ui| self.side_list_menu(ui));

        let filtering = self.library.filtering || !self.library.filter.is_empty();
        let (c, id) = (pos2(r.right() - 56.0, cy), Id::unique("side-filter"));
        if icon_btn(ui, c, 30.0, (ic::FILTER, 12.0), filtering, "Filter", id).clicked() {
            self.library.filtering = !filtering;
            self.library.focus = !filtering;
            self.library.filter.clear();
        }
        if filtering {
            self.side_filter(ui);
        }
    }

    /// What the list shows, in which order, and how.
    fn side_list_menu(&mut self, ui: &mut Ui) {
        let check = |on: bool| if on { ic::CHECK } else { "" };
        let before = (self.side.show, self.side.sort, self.side.compact);
        small_label(ui, "Show");
        for s in LibShow::ALL {
            if menu_item(ui, check(self.side.show == s), s.label()).clicked() {
                self.side.show = s;
            }
        }
        small_label(ui, "Order by");
        for s in LibSort::ALL {
            if menu_item(ui, check(self.side.sort == s), s.label()).clicked() {
                self.side.sort = s;
            }
        }
        small_label(ui, "As");
        for (compact, label) in [(false, "Covers"), (true, "Names only")] {
            if menu_item(ui, check(self.side.compact == compact), label).clicked() {
                self.side.compact = compact;
            }
        }
        if before != (self.side.show, self.side.sort, self.side.compact) {
            self.side.save();
            ui.close();
        }
    }

    fn side_filter(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let (r, _) = ui.allocate_exact_size(vec2(w, 42.0), Sense::hover());
        let r = Rect::from_min_size(r.min + vec2(12.0, 2.0), vec2(w - 24.0, 34.0));
        let focus = std::mem::take(&mut self.library.focus);
        let text = &mut self.library.filter;
        let field = inside(ui, r, |ui| search_field(ui, text, "side-filter", "Filter", r.width(), 34.0, focus));
        if field.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
            self.library.filter.clear();
            self.library.filtering = false;
        }
    }

    pub(super) fn side_list(&mut self, ui: &mut Ui, folded: bool) {
        // What the user chose to see here, and every pin. (Liked Songs is above it, with the places.)
        let kind = self.side.show.kind();
        let mut items = self.sorted_items(None, &self.library.filter, 64);
        items.retain(|it| it.key != "liked" && (kind.is_none_or(|k| k == it.kind) || self.side.pins.contains(&it.key)));
        if items.is_empty() && !folded {
            if !self.library.loaded {
                return side_bones(ui);
            }
            self.side_empty(ui);
        }
        for it in &items {
            let open = Route::from_key(&it.key).is_some_and(|r| r == self.nav.route);
            let resp = if folded { self.rail_cover(ui, it, open) } else { self.side_item(ui, it, open) };
            self.lib_item_clicks(&resp, it);
        }
        ui.add_space(8.0);
    }

    /// Says what would be here.
    fn side_empty(&self, ui: &mut Ui) {
        let what = match self.side.show {
            _ if !self.library.filter.trim().is_empty() => "Nothing matches.",
            LibShow::Playlists => "Your playlists on Spotify show up here.",
            LibShow::Albums => "Albums you save on Spotify show up here.",
            LibShow::Artists => "Artists you follow on Spotify show up here.",
            LibShow::All => "What you save on Spotify shows up here.",
        };
        let g = wrap_galley(ui, what, body(13.0), tone().faint, ui.available_width() - 44.0, 3);
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), g.size().y + 12.0), Sense::hover());
        ui.painter().galley(r.min + vec2(22.0, 6.0), g, TEXT);
    }

    /// One entry of the library list: its cover and name, and whose it is if it isn't the user's.
    fn side_item(&mut self, ui: &mut Ui, it: &LibItem, open: bool) -> Response {
        let compact = self.side.compact;
        let (here, pinned) = (self.is_ctx(&it.key), self.side.pins.contains(&it.key));
        let size = vec2(ui.available_width(), if compact { 34.0 } else { 46.0 });
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let r = rect.shrink2(vec2(10.0, 1.0));
        let cy = r.center().y;
        let hov = hover_ok(ui) && resp.hovered() || resp.context_menu_opened();
        if open {
            ui.painter().rect_filled(r, R_CTRL, tone().raised);
        } else {
            hover_fill(ui, r, resp.id, hov, R_CTRL, tone().raised.gamma_multiply(0.55));
        }
        let mut x = r.left() + 12.0;
        if !compact {
            let a = Rect::from_min_size(pos2(r.left() + 10.0, cy - 16.0), vec2(32.0, 32.0));
            it.art(ui, a, R_ART);
            x = a.right() + 11.0;
        }
        let end = r.right() - if here || pinned { 34.0 } else { 10.0 };
        text_pair(ui, pos2(x, cy), end - x, &it.title, if compact { "" } else { &it.by }, here);
        let c = pos2(r.right() - 18.0, cy);
        if here {
            playing_bars(ui, c, self.pb.playing);
        } else if pinned {
            ui.painter().text(c, Align2::CENTER_CENTER, ic::PIN, icon(10.5), tone().faint);
        }
        describe(&resp, &it.title);
        resp.on_hover_cursor(CursorIcon::PointingHand)
    }

    /// An entry of the library on the rail: just its cover.
    fn rail_cover(&mut self, ui: &mut Ui, it: &LibItem, open: bool) -> Response {
        let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let r = Rect::from_center_size(rect.center(), vec2(40.0, 40.0));
        let back = r.expand(4.5);
        if open {
            ui.painter().rect_filled(back, R_CTRL, tone().lifted);
        } else {
            hover_fill(ui, back, resp.id, hover_ok(ui) && resp.hovered(), R_CTRL, tone().raised);
        }
        it.art(ui, r, R_ART);
        if self.is_ctx(&it.key) {
            let round = if it.kind == LibKind::Artist { 20 } else { R_ART };
            ui.painter().rect_filled(r, round, Color32::from_black_alpha(150));
            playing_bars(ui, r.center(), self.pb.playing);
        }
        describe(&resp, &it.title);
        resp.on_hover_cursor(CursorIcon::PointingHand).on_hover_ui(|ui| {
            ui.spacing_mut().item_spacing.y = 1.0;
            ui.label(line_galley(ui, &it.title, body(13.5), TEXT, 320.0));
            if !it.by.is_empty() {
                ui.label(line_galley(ui, &it.by, body(12.5), tone().dim, 320.0));
            }
        })
    }

    /// Clicks on a library entry: open, double-click to play, right-click for more.
    pub fn lib_item_clicks(&mut self, resp: &Response, it: &LibItem) {
        if resp.clicked() {
            self.acts.extend(Route::from_key(&it.key).map(Act::Go));
        }
        if resp.double_clicked() {
            self.acts.push(Act::PlayKey(it.key.clone()));
        }
        resp.context_menu(|ui| self.place_menu(ui, &it.key));
    }
}

/// Stands in for the list while it loads.
fn side_bones(ui: &mut Ui) {
    for i in 0..6 {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
        bone(ui, Rect::from_min_size(pos2(r.left() + 20.0, r.center().y - 16.0), vec2(32.0, 32.0)), R_ART);
        let w = [96.0, 72.0, 110.0, 84.0][i % 4];
        bone(ui, Rect::from_min_size(pos2(r.left() + 63.0, r.center().y - 6.0), vec2(w, 12.0)), 6);
    }
}
