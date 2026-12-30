//! Home: the songs on repeat, then shelves.

use crate::ui::*;

/// What connecting gives and what it means, for Home and Settings.
pub(crate) const CONNECT_INFO: &str = "Connect Spotify's own home page to get its shelves and the playlists it makes \
    for you, plus artist banners and Spotify's lyrics. This signs in the way Spotify's desktop app does, in your \
    browser. Spotify doesn't support that for other apps: it can stop working, and Spotify could act against \
    accounts that use it.";

/// The least width for songs beside the big cover.
const BESIDE: f32 = 310.0;
/// Space between the big cover and its songs.
const GUTTER: f32 = 28.0;
/// Space between the page's sections.
const SECTION: f32 = 38.0;

impl App {
    pub(crate) fn page_home(&mut self, ui: &mut Ui) {
        let Some(home) = self.home.take() else {
            return home_bones(ui);
        };
        let shelves = std::mem::take(&mut self.shelves);
        let has = |title: &str| shelves.iter().any(|s| s.title.eq_ignore_ascii_case(title));

        // The songs played most lately, or for a new listener, just the last ones.
        let (title, key, songs) = if home.top_tracks.is_empty() {
            ("Recently played", "recent", &home.recent)
        } else {
            ("On repeat", "top", &home.top_tracks)
        };
        if !songs.is_empty() {
            self.featured(ui, title, key, songs);
            ui.add_space(SECTION);
        }
        // The column has these too, when it's there and tall enough.
        if !self.column_jumps {
            self.jump_shelf(ui, &home.jump);
        }
        if key != "recent" && !home.recent.is_empty() && !has("Recently played") {
            self.home_section(ui, "Recently played", |s, ui| s.track_cards(ui, "recent", &home.recent));
        }

        // Spotify's own shelves, then Resona's for what those don't have.
        for s in &shelves {
            self.home_section(ui, &s.title, |app, ui| app.spotify_cards(ui, &s.title, &s.cards));
        }
        if shelves.is_empty() {
            self.connect_offer(ui);
        }
        if !home.top_artists.is_empty() && !has("Your top artists") {
            self.home_section(ui, "Your top artists", |s, ui| s.artist_cards(ui, &home.top_artists));
        }
        if !home.albums.is_empty() {
            self.home_section(ui, "Saved albums", |s, ui| s.album_cards(ui, &home.albums));
        }
        if !home.all_time.is_empty() {
            self.home_section(ui, "All-time favorites", |s, ui| s.track_cards(ui, "alltime", &home.all_time));
        }
        if self.library.len() > 1 && !has("Your playlists") {
            let pls: Vec<Playlist> = self.library.iter().take(16).cloned().collect();
            self.home_section(ui, "Your playlists", |s, ui| s.playlist_cards(ui, &pls));
        }
        self.shelves = shelves;
        self.home = Some(home);
    }

    /// Songs beside one big cover: that of the song under the pointer, else of the one playing.
    fn featured(&mut self, ui: &mut Ui, title: &str, key: &str, songs: &[Track]) {
        let all = Id::unique(("featured-all", key));
        let open = ui.data(|d| d.get_temp::<bool>(all)).unwrap_or(false);
        let w = ui.available_width();
        let (rows, d) = featured_size(w);
        let more = (songs.len() > rows).then_some(if open { "Show less" } else { "Show all" });
        if section_head(ui, title, more) {
            ui.data_mut(|d| d.insert_temp(all, !open));
        }
        let first = if open { songs.len() } else { songs.len().min(rows) };
        if w - d - GUTTER < BESIDE || songs.len() < rows {
            self.track_list(ui, key, songs, ListOpts { art: true, first, ..Default::default() });
            return;
        }
        let origin = ui.cursor().min;
        let cover = Rect::from_min_size(origin, vec2(d, d));
        let list = Rect::from_min_size(pos2(cover.right() + GUTTER, origin.y), vec2(w - d - GUTTER, d));
        let over = ui
            .scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
                self.track_list(ui, key, songs, ListOpts { album: true, first, ..Default::default() })
            })
            .inner;

        let cur = self.cur_uri();
        let id = Id::unique(("featured-cover", key));
        let on_cover = ui.rect_contains_pointer(cover);
        // Moving on to the cover, across the gap, keeps the song there to be clicked.
        let last = id.with("last");
        let near = ui.rect_contains_pointer(cover.with_max_x(list.left()));
        let picked = over.or_else(|| ui.data(|d| d.get_temp::<usize>(last)).filter(|_| near));
        ui.data_mut(|d| {
            if let Some(i) = picked {
                d.insert_temp(last, i);
            } else {
                d.remove::<usize>(last);
            }
        });
        let i = picked
            .or_else(|| songs[..first].iter().position(|t| cur.as_deref() == Some(t.uri.as_str())))
            .unwrap_or(0)
            .min(songs.len() - 1);
        let px = (d * ui.ctx().pixels_per_point()) as u32;
        for t in &songs[..first.min(rows)] {
            if let Some(u) = t.image(px) {
                prefetch(ui, &u, d);
            }
        }
        let t = &songs[i];
        art_dissolve(ui, cover, t.image(px).as_deref(), R_CARD, ic::NOTE, id);

        let resp = ui.interact(cover, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let name = t.album.as_ref().map(|a| a.name.as_str()).unwrap_or_default();
        describe(&resp, name);
        let lit = hover_t(ui, id, on_cover && hover_ok(ui));
        if lit > 0.0 {
            ui.painter().rect_filled(cover, R_CARD, Color32::from_black_alpha((70.0 * lit) as u8));
        }
        let here = cur.as_deref() == Some(t.uri.as_str());
        let c = cover.right_bottom() - vec2(38.0, 38.0);
        let play = ui
            .scope(|ui| {
                ui.set_opacity(lit);
                play_dot(ui, c, 48.0, here && self.pb.playing, id.with("play")).clicked()
            })
            .inner;
        if play {
            self.acts.push(if here {
                Act::Cmd(Cmd::TogglePause)
            } else {
                Act::Play { key: key.to_owned(), tracks: songs.to_vec(), index: i }
            });
        } else if resp.clicked() {
            if let Some(al) = t.album.as_ref().filter(|a| !a.id.is_empty()) {
                self.acts.push(Act::Go(Route::Album(al.id.clone())));
            }
        }
    }

    /// Offer Spotify's own shelves, until they're connected or turned down.
    fn connect_offer(&mut self, ui: &mut Ui) {
        if self.desktop == DesktopState::On || (self.desktop == DesktopState::Off && !self.settings.offer_connect) {
            return;
        }
        let waiting = self.desktop == DesktopState::Waiting;
        Frame::new().fill(tone().hover).corner_radius(R_CARD).inner_margin(Margin::symmetric(24, 22)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(egui::RichText::new("Daily Mix, Discover Weekly and more").font(heavy(18.0)));
            ui.add_space(4.0);
            ui.scope(|ui| {
                ui.set_max_width(ui.available_width().min(680.0));
                ui.add(egui::Label::new(egui::RichText::new(CONNECT_INFO).font(body(14.0)).color(tone().dim)).wrap());
            });
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                self.connect_button(ui);
                if waiting {
                    let t = egui::RichText::new("Finish signing in in your browser.");
                    ui.label(t.font(body(14.0)).color(tone().dim));
                } else if btn(ui, "Not now", Look::Soft, true).clicked() {
                    self.settings.offer_connect = false;
                    self.be.send(Cmd::ApplySettings(self.settings.clone()));
                    self.toasts.push(("You can connect it later in Settings, under Account".into(), Instant::now()));
                }
            });
        });
        ui.add_space(SECTION);
    }

    /// Connect, cancel or disconnect the extra Spotify sign-in, whichever comes next.
    pub(crate) fn connect_button(&mut self, ui: &mut Ui) {
        let (label, look, cmd) = match self.desktop {
            DesktopState::Off => ("Connect", Look::Main, Cmd::DesktopLogin),
            DesktopState::Waiting => ("Cancel", Look::Soft, Cmd::DesktopCancel),
            DesktopState::On => ("Disconnect", Look::Soft, Cmd::DesktopLogout),
        };
        if btn(ui, label, look, true).clicked() {
            self.be.send(cmd);
        }
    }

    fn home_section(&mut self, ui: &mut Ui, title: &str, add: impl FnOnce(&mut Self, &mut Ui)) {
        self.rail_head(ui, title, "");
        add(self, ui);
        ui.add_space(SECTION);
    }

    /// Up to 8 places for "Jump back in": recently played first, then Liked Songs and your
    /// playlists to fill it.
    pub(crate) fn jump_items(&self, jump: &[Shortcut]) -> Vec<Shortcut> {
        let me = self.me.as_ref().map_or("", |m| &m.id);
        let what = |p: &Playlist| {
            if p.owner.id == me { "Playlist".to_owned() } else { format!("Playlist by {}", p.owner.display_name) }
        };
        let mut out: Vec<Shortcut> = jump.iter().take(8).cloned().collect();
        for s in &mut out {
            if let Some(p) = self.library.iter().find(|p| s.key.strip_prefix("playlist:") == Some(&p.id)) {
                s.subtitle = what(p);
            }
        }
        let liked =
            Shortcut { key: "liked".into(), title: "Liked Songs".into(), subtitle: "Your library".into(), image: None };
        let pad = std::iter::once(liked).chain(self.library.iter().map(|p| Shortcut {
            key: format!("playlist:{}", p.id),
            title: p.name.clone(),
            subtitle: what(p),
            image: model::pick_image(&p.images, 120),
        }));
        for s in pad {
            if out.len() >= 8 {
                break;
            }
            if !out.iter().any(|o| o.key == s.key) {
                out.push(s);
            }
        }
        out
    }

    /// "Jump back in" as rows of cards.
    fn jump_shelf(&mut self, ui: &mut Ui, jump: &[Shortcut]) {
        let mut items = self.jump_items(jump);
        let w = ui.available_width();
        let cols = ((w + 10.0) / 250.0).floor().clamp(1.0, 4.0) as usize;
        // Whole rows only, two of them at most (or a few single ones).
        let keep = items.len().min(if cols == 1 { 4 } else { cols * 2 });
        items.truncate(if keep >= cols { keep - keep % cols } else { keep });
        if items.is_empty() {
            return;
        }
        section_head(ui, "Jump back in", None);
        let cw = (w - 10.0 * (cols as f32 - 1.0)) / cols as f32;
        for row in items.chunks(cols) {
            let (r, _) = ui.allocate_exact_size(vec2(w, JUMP_H), Sense::hover());
            for (i, it) in row.iter().enumerate() {
                let at = pos2(r.left() + i as f32 * (cw + 10.0), r.top());
                self.jump_card(ui, Rect::from_min_size(at, vec2(cw, JUMP_H)), it, tone().hover);
            }
            ui.add_space(4.0);
        }
        ui.add_space(SECTION - 4.0);
    }
}

/// How many songs the big cover on a page `w` wide has beside it, and how big that makes it.
fn featured_size(w: f32) -> (usize, f32) {
    let rows = if w >= 1400.0 {
        7
    } else if w >= 1100.0 {
        6
    } else {
        5
    };
    (rows, rows as f32 * ROW_H)
}

/// The page's shapes, while the first load is on its way.
fn home_bones(ui: &mut Ui) {
    let w = ui.available_width();
    let o = ui.cursor().min;
    bone(ui, Rect::from_min_size(o + vec2(0.0, 4.0), vec2(130.0, 20.0)), 7);
    let (rows, d) = featured_size(w);
    let mut y = 42.0;
    let x = if w - d - GUTTER >= BESIDE {
        bone(ui, Rect::from_min_size(o + vec2(0.0, y), vec2(d, d)), R_CARD);
        d + GUTTER
    } else {
        0.0
    };
    let list = Rect::from_min_size(o + vec2(x, y), vec2(w - x, d));
    ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| bone_rows(ui, rows));
    y += d + SECTION;
    bone(ui, Rect::from_min_size(o + vec2(0.0, y + 4.0), vec2(170.0, 20.0)), 7);
    ui.allocate_space(vec2(w, y + 42.0));
    bone_cards(ui, 1);
}
