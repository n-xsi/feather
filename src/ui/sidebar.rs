//! The left sidebar: navigation, the library list (filter, order, pins), what the player needs from
//! the user, and the rail it folds to.

use crate::ui::*;

/// Height of the sidebar's navigation rows.
const NAV_H: f32 = 40.0;

/// The sidebar's places. The last five are "Your music".
static NAV: [(&str, &str, Route); 7] = [
    (ic::HOME, "Home", Route::Home),
    (ic::LIBRARY, "Library", Route::Library(None)),
    (ic::HEART, "Liked songs", Route::Liked),
    (ic::ALBUM, "Albums", Route::Library(Some(LibKind::Album))),
    (ic::PERSON, "Artists", Route::Library(Some(LibKind::Artist))),
    (ic::CLOCK, "Recently played", Route::History),
    (ic::FOLDER, "Local files", Route::Local),
];

/// Something about the player that's worth a card at the foot of the sidebar.
struct Notice {
    title: String,
    line: String,
    /// Spotify's word for the device that has the music, if another one does.
    device: Option<String>,
    /// What can be done about it.
    act: Option<(&'static str, Act)>,
}

impl App {
    /// Whether the sidebar is its rail: the user folded it, or the window is too narrow for it.
    pub(crate) fn folded(&self) -> bool {
        self.side.collapsed || self.fit != Fit::Full
    }

    /// Everything in the library (Liked Songs, playlists, saved albums, followed artists), with
    /// covers at least `px` wide.
    fn lib_items(&self, px: u32) -> Vec<LibItem> {
        let mut out = Vec::new();
        out.push(LibItem {
            key: "liked".into(),
            title: "Liked Songs".into(),
            kind: LibKind::Playlist,
            by: String::new(),
            creator: String::new(),
            songs: 0,
            image: None,
            order: 0,
        });
        let me = self.me.as_ref().map(|m| m.id.as_str()).unwrap_or("");
        for pl in &self.library {
            let mine = pl.owner.id == me || pl.owner.display_name.is_empty();
            out.push(LibItem {
                key: format!("playlist:{}", pl.id),
                title: pl.name.clone(),
                kind: LibKind::Playlist,
                by: if mine { String::new() } else { format!("By {}", pl.owner.display_name) },
                creator: pl.owner.display_name.clone(),
                songs: pl.total(),
                image: model::pick_image(&pl.images, px),
                order: out.len(),
            });
        }
        for al in &self.library_more.albums {
            let by = al.artists.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ");
            out.push(LibItem {
                key: format!("album:{}", al.id),
                title: al.name.clone(),
                kind: LibKind::Album,
                creator: by.clone(),
                by,
                songs: 0,
                image: model::pick_image(&al.images, px),
                order: out.len(),
            });
        }
        for ar in &self.library_more.artists {
            out.push(LibItem {
                key: format!("artist:{}", ar.id),
                title: ar.name.clone(),
                kind: LibKind::Artist,
                by: String::new(),
                creator: ar.name.clone(),
                songs: 0,
                image: model::pick_image(&ar.images, px),
                order: out.len(),
            });
        }
        out
    }

    /// What's said under a playlist: whose it is, or how long if it's the user's own.
    pub(crate) fn playlist_line(&self, pl: &Playlist) -> String {
        let mine = pl.owner.display_name.is_empty() || self.me.as_ref().is_some_and(|m| m.id == pl.owner.id);
        match (mine, pl.total()) {
            (false, _) => format!("By {}", pl.owner.display_name),
            (true, 0) => String::new(),
            (true, n) => plural(n as usize, "song"),
        }
    }

    /// The library as the sidebar lists it: what the user chose to see there, and every pin.
    /// (Liked Songs is above it, with the other places.)
    fn shown_items(&self) -> Vec<LibItem> {
        let kind = self.side.show.kind();
        let mut items = self.sorted_items(None, &self.lib_filter, 64);
        items.retain(|it| it.key != "liked" && (kind.is_none_or(|k| k == it.kind) || self.side.pins.contains(&it.key)));
        items
    }

    /// Library entries of `kind` (all if none) matching `q`, in the chosen order, with Liked Songs
    /// and then pins on top.
    pub(crate) fn sorted_items(&self, kind: Option<LibKind>, q: &str, px: u32) -> Vec<LibItem> {
        let q = q.trim().to_lowercase();
        let mut items: Vec<LibItem> = self
            .lib_items(px)
            .into_iter()
            .filter(|it| kind.is_none_or(|k| k == it.kind))
            .filter(|it| q.is_empty() || [&it.title, &it.creator].iter().any(|s| s.to_lowercase().contains(&q)))
            .collect();
        let jump: Vec<&str> =
            self.home.as_ref().map(|h| h.jump.iter().map(|s| s.key.as_str()).collect()).unwrap_or_default();
        let rank = |it: &LibItem| -> usize {
            if let Some(p) = self.side.recent.iter().position(|k| *k == it.key) {
                p
            } else if let Some(p) = jump.iter().position(|k| *k == it.key) {
                500 + p
            } else {
                1000 + it.order
            }
        };
        match self.side.sort {
            LibSort::Recent => items.sort_by_key(|it| rank(it)),
            LibSort::Alpha => items.sort_by_key(|it| it.title.to_lowercase()),
            LibSort::Creator => items.sort_by_key(|it| (it.creator.to_lowercase(), it.title.to_lowercase())),
        }
        let top = |it: &LibItem| {
            if it.key == "liked" {
                0
            } else if self.side.pins.contains(&it.key) {
                1
            } else {
                2
            }
        };
        items.sort_by_key(|it| top(it));
        items
    }

    /// Open one of the sidebar's places.
    fn open_place(&mut self, to: &Route) {
        if *to == Route::Home {
            self.be.send(Cmd::Home);
        }
        self.acts.push(Act::Go(to.clone()));
    }

    /// Whether the page that's open is this place.
    fn is_open(&self, to: &Route) -> bool {
        match (&self.route, to) {
            (Route::Library(Some(LibKind::Playlist)), Route::Library(None)) => true,
            (route, to) => route == to,
        }
    }

    pub(crate) fn set_collapsed(&mut self, on: bool) {
        self.side.collapsed = on;
        self.side.save();
    }

    pub(crate) fn sidebar(&mut self, ui: &mut Ui, rect: Rect) {
        // Remember what was played lately, for the "Last played" order.
        if let Some(c) = self.pb.context.clone() {
            if self.side.recent.first() != Some(&c) {
                self.side.recent.retain(|k| *k != c);
                self.side.recent.insert(0, c);
                self.side.recent.truncate(200);
                self.side.save();
            }
        }
        if !self.local_requested {
            self.local_requested = true;
            self.scan_local();
        }
        self.poll_folder_pick();

        let folded = self.folded();
        let cy = rect.top() + GAP + TOP_H / 2.0;
        let hole = frame_at(ui.max_rect(), pos2(rect.left() + 30.0, cy));
        let mut foot = rect.bottom();
        if folded {
            mark(ui.painter(), pos2(rect.center().x, cy), 11.0, hole);
            foot -= self.rail_notice(ui, rect);
        } else {
            mark(ui.painter(), pos2(rect.left() + 31.0, cy), 11.0, hole);
            ui.painter().text(pos2(rect.left() + 52.0, cy - 0.5), Align2::LEFT_CENTER, "Resona", heavy(19.0), TEXT);
            let c = pos2(rect.right() - 26.0, cy);
            let tip = "Fold the sidebar (Ctrl+B)";
            if icon_btn(ui, c, 32.0, ic::PANE_CLOSE, 13.0, false, tip, Id::unique("side-fold")).clicked() {
                self.set_collapsed(true);
            }
            foot -= self.side_notice(ui, rect);
        }

        // The list scrolls on its own, or with everything else if that leaves it hardly any room.
        let inner = Rect::from_min_max(pos2(rect.left(), rect.top() + GAP + TOP_H - 4.0), pos2(rect.right(), foot));
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner).id_salt("sidebar"), |ui| {
            ui.set_clip_rect(inner.intersect(ui.clip_rect()));
            ui.spacing_mut().item_spacing.y = 0.0;
            let area = |salt: &str| {
                egui::ScrollArea::vertical().id_salt(salt).auto_shrink([false, false]).scroll_bar_visibility(
                    if folded { egui::scroll_area::ScrollBarVisibility::AlwaysHidden } else { Default::default() },
                )
            };
            let above = if folded { 6.0 * 44.0 } else { 7.0 * NAV_H + 70.0 };
            if inner.height() - above >= 150.0 {
                self.side_places(ui, folded);
                self.side_list_head(ui, folded);
                let out = area("side-list").show(ui, |ui| self.side_list(ui, folded));
                soft_edges(ui, &out);
            } else {
                let out = area("side-all").show(ui, |ui| {
                    self.side_places(ui, folded);
                    self.side_list_head(ui, folded);
                    self.side_list(ui, folded);
                });
                soft_edges(ui, &out);
            }
        });
    }

    /// Home, Library and the places under "Your music". The one that's open has a field behind it,
    /// which slides to the next.
    fn side_places(&mut self, ui: &mut Ui, folded: bool) {
        let top = ui.cursor().top();
        // The rail has no room for all of them; Library leads to the others.
        let shown = |to: &Route| !folded || !matches!(to, Route::Library(Some(_)));
        let open = NAV.iter().position(|(_, _, to)| shown(to) && self.is_open(to));
        let id = Id::unique(("side-pill", folded));
        let lit = ui.ctx().animate_bool_with_time(id, open.is_some(), 0.14);
        let back = ui.painter().add(egui::Shape::Noop);
        let mut target = None;
        for (i, (glyph, label, to)) in NAV.iter().enumerate() {
            if !shown(to) {
                continue;
            }
            if i == 2 && !folded {
                side_label(ui, "Your music");
            }
            let h = if folded { 44.0 } else { NAV_H };
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::hover());
            let r =
                if folded { Rect::from_center_size(r.center(), vec2(46.0, 40.0)) } else { r.shrink2(vec2(10.0, 1.0)) };
            if open == Some(i) {
                target = Some(r);
            }
            let playing = to.key().is_some_and(|k| self.is_ctx(&k));
            if self.side_place(ui, r, glyph, label, open == Some(i), playing, folded).clicked() {
                self.open_place(to);
            }
        }
        // Where the field is, from the top of the list.
        let y = target.map_or_else(|| ui.data(|d| d.get_temp(id.with("y"))).unwrap_or(0.0), |r| r.top() - top);
        ui.data_mut(|d| d.insert_temp(id.with("y"), y));
        let y = ui.ctx().animate_value_with_time(id.with("slide"), y, if lit < 0.5 { 0.0 } else { 0.14 });
        if lit > 0.0 {
            let x = target.map_or(ui.max_rect().x_range().shrink(10.0), |r| r.x_range());
            let r = Rect::from_x_y_ranges(x, top + y..=top + y + if folded { 40.0 } else { NAV_H - 2.0 });
            let fill = tone().raised.gamma_multiply(lit);
            ui.painter().set(back, egui::epaint::RectShape::filled(r, R_CTRL, fill));
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn side_place(
        &mut self,
        ui: &mut Ui,
        r: Rect,
        glyph: &str,
        label: &str,
        open: bool,
        playing: bool,
        folded: bool,
    ) -> Response {
        let id = Id::unique(("side-place", label, folded));
        let resp = ui.interact(r, id, Sense::click());
        let t = if open { 1.0 } else { hover_t(ui, id, resp.hovered()) };
        let c = if folded { r.center() } else { pos2(r.left() + 21.0, r.center().y) };
        ui.painter().text(c, Align2::CENTER_CENTER, glyph, icon(15.0), lerp_color(tone().dim, TEXT, t));
        describe(&resp, label);
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        if folded {
            return resp.on_hover_text(label);
        }
        let col = lerp_color(lerp_color(tone().dim, TEXT, 0.55), TEXT, t);
        ui.painter().text(pos2(r.left() + 44.0, r.center().y), Align2::LEFT_CENTER, label, semi(14.0), col);
        if playing {
            playing_bars(ui, pos2(r.right() - 18.0, r.center().y), self.pb.playing);
        }
        resp
    }

    /// The heading of the library list, with its tools. On the rail: a way to unfold it.
    fn side_list_head(&mut self, ui: &mut Ui, folded: bool) {
        let w = ui.available_width();
        if folded {
            // (A narrow window has no room for the whole sidebar.)
            if self.fit == Fit::Full {
                let (r, _) = ui.allocate_exact_size(vec2(w, 44.0), Sense::hover());
                let tip = "Unfold the sidebar (Ctrl+B)";
                let id = Id::unique("side-unfold");
                if icon_btn(ui, r.center(), 40.0, ic::PANE_OPEN, 15.0, false, tip, id).clicked() {
                    self.set_collapsed(false);
                }
            }
            ui.add_space(8.0);
            return;
        }
        ui.add_space(10.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, 34.0), Sense::hover());
        let title = if self.side.show == LibShow::All { "Your library" } else { self.side.show.label() };
        ui.painter().text(pos2(r.left() + 22.0, r.center().y), Align2::LEFT_CENTER, title, semi(12.5), tone().faint);
        let more = more_btn(ui, pos2(r.right() - 26.0, r.center().y), tone().faint, Id::unique("side-more"));
        egui::Popup::menu(&more).show(|ui| {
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
        });
        let filtering = self.lib_search || !self.lib_filter.is_empty();
        let c = pos2(r.right() - 56.0, r.center().y);
        let id = Id::unique("side-filter");
        if icon_btn(ui, c, 30.0, ic::FILTER, 12.0, filtering, "Filter", id).clicked() {
            self.lib_search = !filtering;
            self.lib_focus = !filtering;
            self.lib_filter.clear();
        }
        if filtering {
            let (r, _) = ui.allocate_exact_size(vec2(w, 42.0), Sense::hover());
            let field = Rect::from_min_size(r.min + vec2(12.0, 2.0), vec2(w - 24.0, 34.0));
            ui.scope_builder(egui::UiBuilder::new().max_rect(field), |ui| {
                let focus = std::mem::take(&mut self.lib_focus);
                let r = search_field(ui, &mut self.lib_filter, "side-filter", "Filter", field.width(), 34.0, focus);
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
                    self.lib_filter.clear();
                    self.lib_search = false;
                }
            });
        }
    }

    fn side_list(&mut self, ui: &mut Ui, folded: bool) {
        let items = self.shown_items();
        if items.is_empty() && !folded {
            if !self.library_loaded {
                for i in 0..6 {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 46.0), Sense::hover());
                    bone(ui, Rect::from_min_size(pos2(r.left() + 20.0, r.center().y - 16.0), vec2(32.0, 32.0)), R_ART);
                    let w = [96.0, 72.0, 110.0, 84.0][i % 4];
                    bone(ui, Rect::from_min_size(pos2(r.left() + 63.0, r.center().y - 6.0), vec2(w, 12.0)), 6);
                }
                return;
            }
            let what = match self.side.show {
                _ if !self.lib_filter.trim().is_empty() => "Nothing matches.",
                LibShow::Playlists => "Your playlists on Spotify show up here.",
                LibShow::Albums => "Albums you save on Spotify show up here.",
                LibShow::Artists => "Artists you follow on Spotify show up here.",
                LibShow::All => "What you save on Spotify shows up here.",
            };
            let g = wrap_galley(ui, what, body(13.0), tone().faint, ui.available_width() - 44.0, 3);
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), g.size().y + 12.0), Sense::hover());
            ui.painter().galley(r.min + vec2(22.0, 6.0), g, TEXT);
        }
        for it in &items {
            let pinned = self.side.pins.contains(&it.key);
            let open = Route::from_key(&it.key).is_some_and(|r| r == self.route);
            let here = self.is_ctx(&it.key);
            let resp =
                if folded { self.rail_cover(ui, it, open, here) } else { self.side_item(ui, it, open, here, pinned) };
            self.lib_item_clicks(&resp, it);
        }
        ui.add_space(8.0);
    }

    /// One entry of the library list: its cover and name, and whose it is if it isn't the user's.
    fn side_item(&mut self, ui: &mut Ui, it: &LibItem, open: bool, here: bool, pinned: bool) -> Response {
        let compact = self.side.compact;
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
    fn rail_cover(&mut self, ui: &mut Ui, it: &LibItem, open: bool, here: bool) -> Response {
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
        if here {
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
    pub(crate) fn lib_item_clicks(&mut self, resp: &Response, it: &LibItem) {
        if resp.clicked() {
            self.acts.extend(Route::from_key(&it.key).map(Act::Go));
        }
        if resp.double_clicked() {
            self.acts.push(Act::PlayKey(it.key.clone()));
        }
        resp.context_menu(|ui| self.place_menu(ui, &it.key));
    }

    /// What can be done with a playlist, album or artist (by key).
    pub(crate) fn place_menu(&mut self, ui: &mut Ui, key: &str) {
        if menu_item(ui, ic::PLAY, "Play").clicked() {
            self.acts.push(Act::PlayKey(key.to_owned()));
            ui.close();
        }
        if menu_item(ui, ic::SHUFFLE, "Shuffle play").clicked() {
            self.acts.push(Act::Cmd(Cmd::Shuffle(true)));
            self.acts.push(Act::PlayKey(key.to_owned()));
            ui.close();
        }
        let pinned = self.side.pins.iter().any(|k| k == key);
        if key != "liked" && (pinned || self.lib_items(64).iter().any(|it| it.key == key)) {
            let (g, l) = if pinned { (ic::UNPIN, "Unpin") } else { (ic::PIN, "Pin to the sidebar") };
            if menu_item(ui, g, l).clicked() {
                if pinned {
                    self.side.pins.retain(|k| k != key);
                } else {
                    self.side.pins.push(key.to_owned());
                }
                self.side.save();
                ui.close();
            }
        }
        if menu_item(ui, ic::COPY, "Copy link").clicked() {
            let link = match key.split_once(':') {
                Some((k, id)) => format!("https://open.spotify.com/{k}/{id}"),
                None => "https://open.spotify.com/collection/tracks".into(),
            };
            ui.ctx().copy_text(link);
            self.toasts.push(("Link copied".into(), Instant::now()));
            ui.close();
        }
    }

    /// What the foot of the sidebar has to say, if anything: that another device has the music, or
    /// what the player needs before it can play.
    fn notice(&self) -> Option<Notice> {
        if let Some(name) = self.other_device() {
            return Some(Notice {
                title: name,
                line: if self.pb.playing { "Playing there now" } else { "Paused there" }.into(),
                device: Some(self.pb.remote.as_ref().map_or_else(String::new, |d| d.kind.clone())),
                act: Some(("Play on this PC", Act::Cmd(Cmd::PlayHere))),
            });
        }
        let (title, line, button) = match &self.engine.state {
            EngineState::NeedKey => {
                ("Add your Soloist key", "Spotify's player needs it before it can play.".to_owned(), "Open settings")
            }
            EngineState::Unpaired => (
                "Pick \"Resona\" in Spotify",
                "Once: open Spotify on your phone or PC and tap the devices icon.".to_owned(),
                "Open settings",
            ),
            EngineState::Failed(e) => ("The player stopped", e.clone(), "Open settings"),
            EngineState::Downloading => ("Getting the player", "Downloading it from Spotify.".to_owned(), ""),
            _ => return None,
        };
        let act = (!button.is_empty()).then_some((button, Act::Go(Route::Settings)));
        Some(Notice { title: title.into(), line, device: None, act })
    }

    /// Do what a notice offers.
    fn heed(&mut self, act: Act) {
        if matches!(act, Act::Go(Route::Settings)) {
            self.settings_tab = SettingsTab::Playback;
        }
        self.acts.push(act);
    }

    /// Draws the notice as a card. Returns the height it took.
    fn side_notice(&mut self, ui: &mut Ui, rect: Rect) -> f32 {
        let Some(n) = self.notice() else { return 0.0 };
        let w = rect.width() - 22.0;
        let x = if n.device.is_some() { 40.0 } else { 14.0 };
        let title = wrap_galley(ui, &n.title, semi(13.5), TEXT, w - x - 12.0, 2);
        let line = wrap_galley(ui, &n.line, body(12.5), tone().dim, w - x - 12.0, 4);
        let text_h = title.size().y + 2.0 + line.size().y;
        let h = 12.0 + text_h + if n.act.is_some() { 12.0 + 34.0 + 12.0 } else { 14.0 };
        let r = Rect::from_min_size(pos2(rect.left() + 12.0, rect.bottom() - h), vec2(w, h));
        ui.painter().rect_filled(r, R_CARD, tone().page);
        if let Some(kind) = &n.device {
            paint_device(ui.painter(), pos2(r.left() + 22.0, r.top() + 12.0 + text_h / 2.0), 17.0, kind, tone().live);
        }
        let at = r.min + vec2(x, 12.0);
        let y = title.size().y + 2.0;
        ui.painter().galley(at, title, TEXT);
        ui.painter().galley(at + vec2(0.0, y), line, TEXT);
        if let Some((label, act)) = n.act {
            let b = Rect::from_min_max(pos2(r.left() + 12.0, r.bottom() - 46.0), r.max - vec2(12.0, 12.0));
            if button(ui, b, Mark::None, label, Look::Soft, Id::unique("side-notice")).clicked() {
                self.heed(act);
            }
        }
        h + 8.0
    }

    /// The notice on the rail: a button that does what it offers. Returns the height it took.
    fn rail_notice(&mut self, ui: &mut Ui, rect: Rect) -> f32 {
        let Some(n) = self.notice() else { return 0.0 };
        let c = pos2(rect.center().x, rect.bottom() - 24.0);
        let tip = match &n.act {
            Some((label, _)) => format!("{}\n{}\n{label}", n.title, n.line),
            None => format!("{}\n{}", n.title, n.line),
        };
        ui.painter().rect_filled(Rect::from_center_size(c, vec2(44.0, 44.0)), R_CARD, tone().page);
        let resp = icon_btn(ui, c, 40.0, "", 15.0, true, &tip, Id::unique("rail-notice"));
        match &n.device {
            Some(kind) => paint_device(ui.painter(), c, 17.0, kind, tone().live),
            None => {
                ui.painter().text(c, Align2::CENTER_CENTER, ic::PC, icon(16.0), TEXT);
            }
        }
        if let Some((_, act)) = n.act.filter(|_| resp.clicked()) {
            self.heed(act);
        }
        52.0
    }
}

/// A quiet label over a group of the sidebar's rows.
fn side_label(ui: &mut Ui, t: &str) {
    ui.add_space(10.0);
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    ui.painter().text(pos2(r.left() + 22.0, r.center().y), Align2::LEFT_CENTER, t, semi(12.5), tone().faint);
}

#[derive(Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub(crate) enum LibSort {
    #[default]
    Recent,
    Alpha,
    Creator,
}

impl LibSort {
    pub(crate) const ALL: [LibSort; 3] = [LibSort::Recent, LibSort::Alpha, LibSort::Creator];

    pub(crate) fn label(self) -> &'static str {
        match self {
            LibSort::Recent => "Last played",
            LibSort::Alpha => "Name",
            LibSort::Creator => "Artist or owner",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LibKind {
    Playlist,
    Album,
    Artist,
}

/// What the sidebar lists under its navigation, besides what's pinned.
#[derive(Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
pub(crate) enum LibShow {
    #[default]
    Playlists,
    Albums,
    Artists,
    All,
}

impl LibShow {
    const ALL: [LibShow; 4] = [LibShow::Playlists, LibShow::Albums, LibShow::Artists, LibShow::All];

    fn label(self) -> &'static str {
        match self {
            LibShow::Playlists => "Playlists",
            LibShow::Albums => "Albums",
            LibShow::Artists => "Artists",
            LibShow::All => "Everything saved",
        }
    }

    fn kind(self) -> Option<LibKind> {
        match self {
            LibShow::Playlists => Some(LibKind::Playlist),
            LibShow::Albums => Some(LibKind::Album),
            LibShow::Artists => Some(LibKind::Artist),
            LibShow::All => None,
        }
    }
}

/// Sidebar choices, kept between runs in the data folder.
#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub(crate) struct SidePrefs {
    pub(crate) collapsed: bool,
    pub(crate) compact: bool,
    pub(crate) sort: LibSort,
    pub(crate) show: LibShow,
    /// Keys pinned to the top of the library.
    pub(crate) pins: Vec<String>,
    /// Keys of what was played, newest first (for "Last played").
    pub(crate) recent: Vec<String>,
    /// Folders searched for local music; none set means the Music folder.
    pub(crate) local_dirs: Option<Vec<String>>,
}

impl SidePrefs {
    pub(crate) fn path() -> std::path::PathBuf {
        config::data_dir().join("sidebar.json")
    }
    pub(crate) fn load() -> Self {
        std::fs::read(Self::path()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
    }
    pub(crate) fn save(&self) {
        // Previews use sample data; never write it over the real choices.
        if std::env::var("RESONA_PREVIEW").is_ok() {
            return;
        }
        if let Ok(b) = serde_json::to_vec_pretty(self) {
            let _ = std::fs::write(Self::path(), b);
        }
    }
}

pub(crate) struct LibItem {
    pub(crate) key: String,
    pub(crate) title: String,
    pub(crate) kind: LibKind,
    /// What's said under it: the album's artists, or whose playlist it is unless it's the user's own.
    pub(crate) by: String,
    /// Artist or owner, to sort and filter by.
    pub(crate) creator: String,
    /// How many songs a playlist has, if that's known.
    pub(crate) songs: u32,
    pub(crate) image: Option<String>,
    /// Position in the library as Spotify lists it.
    pub(crate) order: usize,
}

impl LibItem {
    pub(crate) fn art(&self, ui: &Ui, rect: Rect, r: u8) {
        let (round, glyph) = match self.kind {
            LibKind::Playlist => (r, ic::LIST),
            LibKind::Album => (r, ic::ALBUM),
            LibKind::Artist => ((rect.width() / 2.0) as u8, ic::PERSON),
        };
        art(ui, rect, self.image.as_deref(), round, glyph);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Version 0.5.6 and older also kept which part of the library was shown, as `kind`.
    #[test]
    fn choices_saved_by_older_versions_still_load() {
        let old = r#"{"collapsed": true, "compact": true, "sort": "Creator", "kind": "Album",
            "pins": ["playlist:a"], "recent": ["album:b", "liked"], "local_dirs": ["D:\\Music"]}"#;
        let p: SidePrefs = serde_json::from_str(old).unwrap();
        assert!(p.collapsed && p.compact && p.sort == LibSort::Creator && p.show == LibShow::Playlists);
        assert_eq!((p.pins, p.recent), (vec!["playlist:a".to_owned()], vec!["album:b".to_owned(), "liked".to_owned()]));
        assert_eq!(p.local_dirs, Some(vec!["D:\\Music".to_owned()]));
    }
}
