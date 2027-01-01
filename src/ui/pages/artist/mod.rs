mod banner;
mod discography;
mod header;
mod overview;
mod songs;

use crate::ui::prelude::*;
use banner::Wash;
use songs::SongSort;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArtistTab {
    #[default]
    Overview,
    Songs,
    Discography,
}

const TABS: [(ArtistTab, &str); 3] =
    [(ArtistTab::Overview, "Overview"), (ArtistTab::Songs, "All songs"), (ArtistTab::Discography, "Discography")];

#[derive(Default)]
pub struct Artists {
    /// By key, "artist:ID"
    pub pages: HashMap<String, ArtistPage>,
    pub view: ArtistView,
    /// By artist id
    pub songs: HashMap<String, Vec<Track>>,
    /// (URL, blurred picture)
    washes: Vec<(String, Wash)>,
}

/// Reset when another artist is opened.
#[derive(Default)]
pub struct ArtistView {
    id: String,
    tab: ArtistTab,
    /// `None` shows all
    group: Option<&'static str>,
    /// Pass in which the songs were last drawn
    songs_drawn: Option<u64>,
    filter: String,
    sort: SongSort,
    /// 10 popular songs instead of 5
    more: bool,
    scroll_to_tabs: bool,
    stay: Stay,
}

impl ArtistView {
    pub fn on_tab(id: &str, tab: ArtistTab) -> Self {
        ArtistView { id: id.to_owned(), tab, ..Default::default() }
    }

    /// From elsewhere on the page, so it also scrolls there.
    fn go_to(&mut self, tab: ArtistTab, group: Option<&'static str>) {
        (self.tab, self.group, self.scroll_to_tabs) = (tab, group, true);
    }
}

impl App {
    pub fn page_artist(&mut self, ui: &mut Ui, id: &str) {
        let key = format!("artist:{id}");
        let Some(a) = self.artists.pages.remove(&key) else {
            return bones(ui);
        };
        if self.artists.view.id != id {
            self.artists.view = ArtistView::on_tab(id, ArtistTab::Overview);
        }
        let before = (self.artists.view.tab, self.artists.view.group);
        self.artist_header(ui, &a, &key);
        ui.add_space(26.0);
        self.artist_tabs(ui);
        // songs and discography start with a row of controls, keep it close to the tabs
        ui.add_space(if self.artists.view.tab == ArtistTab::Overview { 24.0 } else { 8.0 });
        match self.artists.view.tab {
            ArtistTab::Overview => self.artist_overview(ui, &a, &key),
            ArtistTab::Songs => self.artist_all_songs(ui, &a),
            ArtistTab::Discography => self.artist_discography(ui, &a),
        }
        let view = &mut self.artists.view;
        view.stay.keep(ui, (view.tab, view.group) != before);
        self.artists.pages.insert(key, a);
    }

    fn artist_tabs(&mut self, ui: &mut Ui) {
        let view = &mut self.artists.view;
        if std::mem::take(&mut view.scroll_to_tabs) {
            // just below the top row
            let r = Rect::from_min_size(ui.cursor().min - vec2(0.0, TOP_H + 4.0), vec2(1.0, 36.0));
            ui.scroll_to_rect(r, Some(egui::Align::Min));
        }
        let at = TABS.iter().position(|(t, _)| *t == view.tab).unwrap_or(0);
        if let Some(i) = tabs(ui, &TABS.map(|(_, label)| label), at, "artist-tab") {
            view.tab = TABS[i].0;
            view.group = None;
        }
    }
}

/// (size, gap beside it)
fn portrait_size(w: f32) -> (f32, f32) {
    let d = (w * 0.22).clamp(96.0, 188.0).floor();
    (d, if w >= 700.0 { 30.0 } else { 20.0 })
}

/// Placeholder while it loads
fn bones(ui: &mut Ui) {
    let w = ui.available_width();
    let o = ui.cursor().min + vec2(0.0, 14.0);
    let (d, gap) = portrait_size(w);
    bone(ui, Rect::from_min_size(o, vec2(d, d)), (d / 2.0) as u8);
    let x = d + gap;
    bone(ui, Rect::from_min_size(o + vec2(x, d * 0.2), vec2(w * 0.32, 40.0)), 10);
    bone(ui, Rect::from_min_size(o + vec2(x, d * 0.2 + 56.0), vec2(w * 0.2, 14.0)), 7);
    ui.add_space(d + 100.0);
    bone_rows(ui, 5);
}
