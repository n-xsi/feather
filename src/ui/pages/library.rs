//! The library page: everything saved, as covers.

use crate::ui::{
    prelude::*,
    sidebar::{LibKind, LibSort},
};

const TABS: [(Option<LibKind>, &str); 4] = [
    (None, "All"),
    (Some(LibKind::Playlist), "Playlists"),
    (Some(LibKind::Album), "Albums"),
    (Some(LibKind::Artist), "Artists"),
];

impl App {
    pub fn page_library(&mut self, ui: &mut Ui, kind: Option<LibKind>) {
        page_title(ui, "Library");
        self.library_tools(ui, kind);
        ui.add_space(22.0);

        let items = self.sorted_items(kind, &self.library.page_filter, 300);
        // (Liked Songs is always there.)
        if !self.library.loaded && items.iter().all(|it| it.key == "liked") {
            return bone_cards(ui, 2);
        }
        if items.is_empty() {
            let (what, how) = match kind {
                _ if !self.library.page_filter.trim().is_empty() => ("Nothing matches", ""),
                Some(LibKind::Album) => ("No saved albums", "Albums you save on Spotify show up here."),
                Some(LibKind::Artist) => ("No artists yet", "Artists you follow on Spotify show up here."),
                _ => ("Nothing saved yet", "Playlists, albums and artists you save on Spotify show up here."),
            };
            return empty(ui, what, how);
        }
        self.card_grid(ui, items.len(), |s, ui, rect, i| {
            let it = &items[i];
            let sub = if it.songs > 0 && it.by.is_empty() { plural(it.songs as usize, "song") } else { it.by.clone() };
            let round = it.kind == LibKind::Artist;
            let face = Face { image: it.image.as_deref(), round, title: &it.title, subtitle: &sub };
            let resp = s.card(ui, rect, Id::unique(("library", &it.key)), &it.key, face);
            s.lib_item_clicks(&resp, it);
        });
    }

    /// Kinds on the left, filter and order on the right, or below where that's tight.
    fn library_tools(&mut self, ui: &mut Ui, kind: Option<LibKind>) {
        let w = ui.available_width();
        let wide = w >= 600.0;
        let tools = (w - 290.0).min(390.0);
        let top = ui.cursor().min;
        let left = Rect::from_min_size(top, vec2(if wide { w - tools } else { w }, 36.0));
        let at = TABS.iter().position(|(k, _)| *k == kind).unwrap_or(0);
        let picked = inside(ui, left, |ui| tabs(ui, &TABS.map(|(_, label)| label), at, "library-tab"));
        if let Some(i) = picked {
            self.nav.route = Route::Library(TABS[i].0);
        }
        let right = if wide {
            Rect::from_min_size(pos2(top.x + w - tools, top.y), vec2(tools, 36.0))
        } else {
            ui.add_space(8.0);
            Rect::from_min_size(ui.cursor().min, vec2(w, 36.0))
        };
        let row = egui::UiBuilder::new().max_rect(right).layout(egui::Layout::right_to_left(egui::Align::Center));
        ui.scope_builder(row, |ui| {
            if choice(ui, &mut self.side.sort, &LibSort::ALL.map(|s| (s, s.label()))) {
                self.side.save();
            }
            let w = if wide { ui.available_width().min(220.0) } else { ui.available_width() };
            search_field(ui, &mut self.library.page_filter, "library", "Filter", w, 36.0, false);
        });
    }
}
