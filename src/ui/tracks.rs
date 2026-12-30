//! Song lists, and the shelves of covers used on most pages.

use crate::ui::*;

/// Height of a card below its cover: a title and a line under it.
const CARD_TEXT: f32 = 50.0;

impl App {
    /// Play and shuffle, under a page's title. Returns where the next button could start.
    pub(crate) fn play_buttons(&mut self, ui: &mut Ui, at: Pos2, key: &str, tracks: &[Track]) -> f32 {
        let here = self.is_ctx(key);
        let playing = here && self.pb.playing;
        let r = Rect::from_min_size(at, vec2(112.0, 44.0));
        let label = if playing { "Pause" } else { "Play" };
        if button(ui, r, Mark::Play(playing), label, Look::Main, Id::unique(("page-play", key))).clicked()
            && !tracks.is_empty()
        {
            self.acts.push(if here { Act::Cmd(Cmd::TogglePause) } else { Act::PlayKey(key.to_owned()) });
        }
        let on = self.pb.shuffle;
        let c = pos2(r.right() + 32.0, r.center().y);
        let tip = if on { "Turn shuffle off" } else { "Turn shuffle on" };
        if icon_btn(ui, c, 40.0, ic::SHUFFLE, 16.0, on, tip, Id::unique(("page-shuffle", key))).clicked() {
            self.acts.push(Act::Cmd(Cmd::Shuffle(!on)));
        }
        if on {
            ui.painter().circle_filled(c + vec2(0.0, 15.0), 2.0, tone().live);
        }
        c.x + 20.0
    }

    /// A list of songs. Returns the one under the pointer.
    pub(crate) fn track_list(&mut self, ui: &mut Ui, key: &str, tracks: &[Track], o: ListOpts) -> Option<usize> {
        // The playlist whose songs can be moved and removed here, if this is one.
        let editing = key.strip_prefix("playlist:").filter(|_| o.edit);
        let (w, n) = (ui.available_width(), if o.first > 0 { o.first.min(tracks.len()) } else { tracks.len() });
        let origin = ui.cursor().min;
        let row = |i: usize| Rect::from_min_size(origin + vec2(0.0, i as f32 * ROW_H), vec2(w, ROW_H));

        let cur = self.cur_uri();
        let can_hover = hover_ok(ui);
        let clip = ui.clip_rect();
        // Only rows inside the viewport are laid out; art for rows just outside it is
        // requested early so it's ready by the time it scrolls in.
        let first = (((clip.top() - origin.y) / ROW_H).floor().max(0.0) as usize).min(n);
        let last = ((((clip.bottom() - origin.y) / ROW_H).ceil().max(0.0)) as usize).min(n);
        if o.art {
            let ahead = 14;
            for i in (first.saturating_sub(ahead)..first).chain(last..(last + ahead).min(n)) {
                if let Some(u) = tracks[i].image(64) {
                    prefetch(ui, &u, 40.0);
                }
            }
        }
        let mut drag_from = None;
        let mut under = None;
        for (i, t) in tracks.iter().enumerate().take(last).skip(first) {
            let rect = row(i);
            let id = Id::unique(("row", key, i));
            let sense = if editing.is_some() { Sense::click_and_drag() } else { Sense::click() };
            let resp = ui.interact(rect, id, sense);
            if resp.drag_started_by(egui::PointerButton::Primary) {
                drag_from = Some(i);
            }
            let over = can_hover && ui.rect_contains_pointer(rect);
            if over {
                under = Some(i);
            }
            let now = (cur.as_deref() == Some(t.uri.as_str())).then_some(self.pb.playing);
            let menu_open = resp.context_menu_opened() || egui::Popup::is_id_open(ui.ctx(), id.with("menu"));
            let look = RowLook {
                lead: (i + 1).to_string(),
                art: o.art,
                side: if o.album { album_of(t) } else { None },
                liked: self.liked(t, key),
                now,
                off: !t.playable(),
                grip: editing.is_some(),
                known: !o.by.is_empty() && t.artists.iter().all(|a| o.by.iter().any(|b| a.id == b.id)),
                cross: None,
                lit: over || menu_open,
            };
            let off = look.off;
            let hits = self.song_row(ui, rect, id, t, look);
            if hits.play || (resp.double_clicked() && !off) {
                self.acts.push(if now.is_some() && hits.play {
                    Act::Cmd(Cmd::TogglePause)
                } else {
                    Act::Play { key: key.to_owned(), tracks: tracks.to_vec(), index: i }
                });
            }
            egui::Popup::menu(&hits.more).id(id.with("menu")).show(|ui| self.track_menu(ui, key, tracks, i, editing));
            resp.context_menu(|ui| self.track_menu(ui, key, tracks, i, editing));
        }
        if let Some(pl) = editing {
            let rows: Vec<Rect> = (0..n).map(row).collect();
            if let Some((from, to)) = crate::ui::pages::reorder(ui, &rows, drag_from, key) {
                self.move_in_playlist(pl, tracks, from, to);
            }
        }
        ui.allocate_space(vec2(w, n as f32 * ROW_H));
        under
    }

    /// What can be done with song `i` of a list.
    fn track_menu(&mut self, ui: &mut Ui, key: &str, tracks: &[Track], i: usize, editing: Option<&str>) {
        let t = &tracks[i];
        if menu_item(ui, ic::PLAY, "Play").clicked() {
            self.acts.push(Act::Play { key: key.to_owned(), tracks: tracks.to_vec(), index: i });
            ui.close();
        }
        if menu_item(ui, ic::QUEUE, "Play next").clicked() {
            self.acts.push(Act::Cmd(Cmd::PlayNext(t.clone())));
            ui.close();
        }
        if menu_item(ui, ic::ADD, "Add to queue").clicked() {
            self.acts.push(Act::Cmd(Cmd::Enqueue(t.clone())));
            ui.close();
        }
        // (Only songs on Spotify have an id; files can't be added to its playlists.)
        if !t.id.is_empty() {
            sub_menu(ui, ic::LIST, "Add to playlist", |ui| self.add_to_menu(ui, t, editing));
        }
        if let Some(pl) = editing {
            self.playlist_menu_items(ui, pl, tracks, i);
        }
        self.go_menu_items(ui, t);
        if let Some(p) = crate::local::path_of(&t.uri) {
            if menu_item(ui, ic::FOLDER, "Show in folder").clicked() {
                show_in_folder(&p);
                ui.close();
            }
        }
        if !t.id.is_empty() {
            if menu_item(ui, ic::COPY, "Copy link").clicked() {
                let kind = if t.kind.is_empty() { "track" } else { &t.kind };
                ui.ctx().copy_text(format!("https://open.spotify.com/{kind}/{}", t.id));
                self.toasts.push(("Link copied".into(), Instant::now()));
                ui.close();
            }
        }
        self.like_menu_item(ui, t, key);
    }

    fn move_in_playlist(&mut self, id: &str, tracks: &[Track], from: usize, to: usize) {
        let uri = tracks[from].uri.clone();
        self.acts.push(Act::EditPlaylist(id.to_owned(), Edit::Move { uri, from, to }));
    }

    /// The playlists a song can be added to, in the sidebar's order. `open` is the playlist it's
    /// being added from, which is left out.
    fn add_to_menu(&mut self, ui: &mut Ui, t: &Track, open: Option<&str>) {
        let lists: Vec<(String, String)> = self
            .sorted_items(Some(LibKind::Playlist), "", 64)
            .into_iter()
            .filter_map(|it| Some((it.key.strip_prefix("playlist:")?.to_owned(), it.title)))
            .filter(|(id, _)| Some(id.as_str()) != open && self.can_edit(id))
            .collect();
        if lists.is_empty() {
            small_label(ui, "No playlists to add to");
        }
        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            for (id, title) in lists {
                if menu_name(ui, &title).clicked() {
                    self.acts.push(Act::EditPlaylist(id, Edit::Add(t.clone())));
                    ui.close();
                }
            }
        });
    }

    /// Menu entries for song `i` of a playlist the user can change.
    fn playlist_menu_items(&mut self, ui: &mut Ui, id: &str, tracks: &[Track], i: usize) {
        let t = &tracks[i];
        let last = tracks.len() - 1;
        if last > 0 {
            sub_menu(ui, ic::SORT, "Move", |ui| {
                let spots = [
                    (ic::UP, "To the top", i > 0, 0),
                    (ic::UP, "Up", i > 0, i.saturating_sub(1)),
                    (ic::DOWN, "Down", i < last, i + 1),
                    (ic::DOWN, "To the bottom", i < last, last),
                ];
                for (glyph, label, possible, to) in spots {
                    if possible && menu_item(ui, glyph, label).clicked() {
                        self.move_in_playlist(id, tracks, i, to);
                        ui.close();
                    }
                }
            });
        }
        // The Web API removes songs by URI, which doesn't work for local files.
        if !t.is_local {
            let copies = tracks.iter().filter(|x| x.uri == t.uri).count();
            let label = match copies {
                1 => "Remove from this playlist".to_owned(),
                n => format!("Remove all {n} copies from this playlist"),
            };
            if menu_item(ui, ic::CLOSE, &label).clicked() {
                self.acts.push(Act::EditPlaylist(id.to_owned(), Edit::Remove(t.clone())));
                ui.close();
            }
        }
    }

    /// How many cards fit in a row, how wide they are, and the space between them.
    pub(crate) fn shelf_layout(ui: &Ui) -> (usize, f32, f32) {
        let w = ui.available_width();
        let gap = 20.0;
        // Wide pages have bigger covers, not only more of them.
        let least = egui::remap_clamp(w, 900.0..=1700.0, 152.0..=196.0);
        let n = (((w + gap) / (least + gap)).floor() as usize).max(2);
        let cw = (w - gap * (n as f32 - 1.0)) / n as f32;
        (n, cw, gap)
    }

    /// A cover with its title under it. `play_key` is what its play button plays, and whether
    /// that's on now.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn card(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        id: Id,
        image: Option<&str>,
        round: bool,
        title: &str,
        subtitle: &str,
        play_key: Option<(String, bool)>,
    ) -> Response {
        let here = play_key.as_ref().is_some_and(|(_, here)| *here);
        let playing = here && self.pb.playing;
        let (resp, clicked) = self.card_face(ui, rect, id, image, round, title, subtitle, here, playing);
        if let Some((key, _)) = play_key.filter(|_| clicked) {
            self.acts.push(if here { Act::Cmd(Cmd::TogglePause) } else { Act::PlayKey(key) });
        }
        resp
    }

    /// Draws a card. Returns its response, and whether its play button was clicked.
    #[allow(clippy::too_many_arguments)]
    fn card_face(
        &mut self,
        ui: &mut Ui,
        rect: Rect,
        id: Id,
        image: Option<&str>,
        round: bool,
        title: &str,
        subtitle: &str,
        here: bool,
        playing: bool,
    ) -> (Response, bool) {
        let resp = ui.interact(rect, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        describe(&resp, title);
        let hov = hover_ok(ui) && ui.rect_contains_pointer(rect);
        let t = hover_t(ui, id, hov);
        let a = Rect::from_min_size(rect.min, vec2(rect.width(), rect.width()));
        let r = if round { (a.width() / 2.0) as u8 } else { R_CARD };
        if image.is_none() && title == "Liked Songs" {
            liked_art(ui.painter(), a, r);
        } else {
            art(ui, a, image, r, if round { ic::PERSON } else { ic::NOTE });
        }
        if t > 0.0 {
            ui.painter().rect_filled(a, r, Color32::from_black_alpha((70.0 * t) as u8));
        }
        let col = if here { tone().live } else { TEXT };
        let g = line_galley(ui, title, semi(14.0), col, rect.width());
        ui.painter().galley(pos2(rect.left(), a.bottom() + 11.0), g, col);
        let g = line_galley(ui, subtitle, body(12.5), tone().dim, rect.width());
        ui.painter().galley(pos2(rect.left(), a.bottom() + 30.0), g, TEXT);
        // The button's spot always plays, even in a frame where hover is off and it isn't
        // drawn, so a click there never falls through to the card and opens it instead.
        let inset = if round { a.width() * 0.17 } else { 30.0 };
        let c = a.right_bottom() - vec2(inset, inset);
        let clicked = if hov || playing || t > 0.0 {
            ui.scope(|ui| {
                ui.set_opacity(if playing { 1.0 } else { t });
                play_dot(ui, c, 40.0, playing, id.with("play")).clicked()
            })
            .inner
        } else {
            ui.interact(Rect::from_center_size(c, vec2(40.0, 40.0)), id.with("play"), Sense::click()).clicked()
        };
        (resp, clicked)
    }

    /// One row of cards: as many as fit, or under a `rail_head`, all of them, scrolled sideways.
    pub(crate) fn shelf<T>(
        &mut self,
        ui: &mut Ui,
        items: &[T],
        mut f: impl FnMut(&mut Self, &mut Ui, Rect, usize, &T),
    ) {
        let (n, cw, gap) = Self::shelf_layout(ui);
        let ch = cw + CARD_TEXT;
        let origin = ui.cursor().min;
        let row = Rect::from_min_size(origin, vec2(ui.available_width(), ch));
        if let Some((head, id)) = self.rail.take() {
            ui.allocate_space(row.size());
            if ui.is_rect_visible(row) || ui.is_rect_visible(head) {
                let step = cw + gap;
                let x = rail_scroll(ui, head, row, id, (items.len(), n), step);
                let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(row));
                inner.set_clip_rect(row.intersect(ui.clip_rect()));
                for (i, it) in items.iter().enumerate() {
                    let rect = Rect::from_min_size(origin + vec2(i as f32 * step - x, 0.0), vec2(cw, ch));
                    if rect.right() > row.left() && rect.left() < row.right() {
                        f(self, &mut inner, rect, i, it);
                    }
                }
            }
            return;
        }
        let items = if ui.is_rect_visible(row) { items } else { &items[..0] };
        for (i, it) in items.iter().take(n).enumerate() {
            let rect = Rect::from_min_size(origin + vec2(i as f32 * (cw + gap), 0.0), vec2(cw, ch));
            f(self, ui, rect, i, it);
        }
        ui.allocate_space(vec2(ui.available_width(), ch));
    }

    /// A heading for the `shelf` that follows, which gets arrows to scroll it with. `of` is what
    /// it's about, if that changes: each starts at its first card.
    pub(crate) fn rail_head(&mut self, ui: &mut Ui, title: &str, of: &str) {
        let w = ui.available_width();
        let g = line_galley(ui, title, heavy(20.0), TEXT, w - 84.0);
        let (r, _) = ui.allocate_exact_size(vec2(w, 30.0), Sense::hover());
        ui.painter().galley(pos2(r.left(), r.center().y - g.size().y / 2.0), g, TEXT);
        ui.add_space(8.0);
        self.rail = Some((r, Id::unique(("rail", title, of))));
    }

    /// Cards from Spotify's home page: click to open, or play from the button.
    pub(crate) fn spotify_cards(&mut self, ui: &mut Ui, title: &str, cards: &[Card]) {
        let cur = self.cur_uri();
        // Like other songs on Home, they play on their own, followed by radio.
        let songs = |i: usize| {
            let tracks: Vec<Track> = cards.iter().filter_map(|c| c.track.clone()).collect();
            let index = cards[..i].iter().filter(|c| c.track.is_some()).count();
            Act::Play { key: format!("home:{title}"), tracks, index }
        };
        self.shelf(ui, cards, |s, ui, rect, i, c| {
            let here = match &c.track {
                Some(t) => cur.as_deref() == Some(t.uri.as_str()),
                None => s.is_ctx(&c.key),
            };
            let round = c.key.starts_with("artist:");
            let id = Id::unique(("spcard", title, i));
            let playing = here && s.pb.playing;
            let (r, play) = s.card_face(ui, rect, id, c.image.as_deref(), round, &c.title, &c.subtitle, here, playing);
            if play {
                // (A song plays from this row, not as a page of its own.)
                s.acts.push(match &c.track {
                    _ if here => Act::Cmd(Cmd::TogglePause),
                    Some(_) => songs(i),
                    None => Act::PlayKey(c.key.clone()),
                });
            } else if r.double_clicked() && c.track.is_some() {
                s.acts.push(songs(i));
            } else if r.clicked() {
                let to = match &c.track {
                    Some(t) => t.album.as_ref().filter(|a| !a.id.is_empty()).map(|a| Route::Album(a.id.clone())),
                    None => Route::from_key(&c.key),
                };
                s.acts.extend(to.map(Act::Go));
            }
        });
    }

    /// Like `shelf`, but wrapping onto as many rows as the items need.
    pub(crate) fn card_grid<T>(
        &mut self,
        ui: &mut Ui,
        items: &[T],
        mut f: impl FnMut(&mut Self, &mut Ui, Rect, usize, &T),
    ) {
        let (n, cw, gap) = Self::shelf_layout(ui);
        let ch = cw + CARD_TEXT;
        for (row, chunk) in items.chunks(n).enumerate() {
            let origin = ui.cursor().min;
            let r = Rect::from_min_size(origin, vec2(ui.available_width(), ch));
            if ui.is_rect_visible(r) {
                for (i, it) in chunk.iter().enumerate() {
                    let rect = Rect::from_min_size(origin + vec2(i as f32 * (cw + gap), 0.0), vec2(cw, ch));
                    f(self, ui, rect, row * n + i, it);
                }
            }
            ui.allocate_space(vec2(ui.available_width(), ch));
            ui.add_space(14.0);
        }
    }

    /// Songs as covers. Clicking one opens its album; its button plays it, and what follows it here.
    pub(crate) fn track_cards(&mut self, ui: &mut Ui, key: &str, tracks: &[Track]) {
        let cur = self.cur_uri();
        self.shelf(ui, tracks, |s, ui, rect, i, t| {
            let here = cur.as_deref() == Some(t.uri.as_str());
            let playing = here && s.pb.playing;
            let id = Id::unique(("tcard", key, i));
            let img = t.image(300);
            let (r, play) = s.card_face(ui, rect, id, img.as_deref(), false, &t.name, &t.artist_line(), here, playing);
            if play && here {
                s.acts.push(Act::Cmd(Cmd::TogglePause));
            } else if play || r.double_clicked() {
                s.acts.push(Act::Play { key: key.into(), tracks: tracks.to_vec(), index: i });
            } else if r.clicked() {
                if let Some(al) = t.album.as_ref().filter(|a| !a.id.is_empty()) {
                    s.acts.push(Act::Go(Route::Album(al.id.clone())));
                }
            }
        });
    }

    pub(crate) fn artist_cards(&mut self, ui: &mut Ui, artists: &[Artist]) {
        self.shelf(ui, artists, |s, ui, rect, _i, a| {
            let key = format!("artist:{}", a.id);
            let here = s.is_ctx(&key);
            let img = model::pick_image(&a.images, 300);
            let id = Id::unique(("acard", &a.id));
            let r = s.card(ui, rect, id, img.as_deref(), true, &a.name, "", Some((key, here)));
            if r.clicked() {
                s.acts.push(Act::Go(Route::Artist(a.id.clone())));
            }
        });
    }

    pub(crate) fn album_cards(&mut self, ui: &mut Ui, albums: &[Album]) {
        self.shelf(ui, albums, |s, ui, rect, _i, al| {
            let key = format!("album:{}", al.id);
            let here = s.is_ctx(&key);
            let by = al.artists.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", ");
            let img = model::pick_image(&al.images, 300);
            let id = Id::unique(("alcard", &al.id));
            let r = s.card(ui, rect, id, img.as_deref(), false, &al.name, &by, Some((key, here)));
            if r.clicked() {
                s.acts.push(Act::Go(Route::Album(al.id.clone())));
            }
        });
    }

    pub(crate) fn playlist_cards(&mut self, ui: &mut Ui, pls: &[Playlist]) {
        self.shelf(ui, pls, |s, ui, rect, _i, pl| {
            let key = format!("playlist:{}", pl.id);
            let here = s.is_ctx(&key);
            let desc = model::clean_html(&pl.description);
            let sub = if desc.is_empty() { s.playlist_line(pl) } else { desc };
            let img = model::pick_image(&pl.images, 300);
            let id = Id::unique(("plcard", &pl.id));
            let r = s.card(ui, rect, id, img.as_deref(), false, &pl.name, &sub, Some((key, here)));
            if r.clicked() {
                s.acts.push(Act::Go(Route::Playlist(pl.id.clone())));
            }
        });
    }
}

/// Arrows in a rail's heading, and the wheel moving it sideways. Returns how far it's scrolled.
/// `count` cards, of which `fit` are visible, are `step` apart.
fn rail_scroll(ui: &mut Ui, head: Rect, row: Rect, id: Id, (count, fit): (usize, usize), step: f32) -> f32 {
    let most = count.saturating_sub(fit) as f32 * step;
    let (mut x, mut to): (Spring, f32) = ui.data(|d| d.get_temp(id)).unwrap_or_default();
    to = to.clamp(0.0, most);
    let mut page = 0.0;
    if most > 0.0 {
        for (k, dir) in [-1.0f32, 1.0].into_iter().enumerate() {
            let c = pos2(head.right() - 49.0 + k as f32 * 34.0, head.center().y);
            let on = if dir < 0.0 { to > 1.0 } else { to < most - 1.0 };
            let r = Rect::from_center_size(c, vec2(30.0, 30.0));
            let resp = ui.interact(r, id.with(k), if on { Sense::click() } else { Sense::hover() });
            let t = hover_t(ui, id.with(k), on && resp.hovered());
            if t > 0.0 {
                ui.painter().circle_filled(c, 15.0, tone().raised.gamma_multiply(t));
            }
            let col = if on { lerp_color(tone().dim, TEXT, t) } else { tone().lifted };
            describe(&resp, if dir < 0.0 { "Back" } else { "More" });
            let tip = c + vec2(2.5 * dir, 0.0);
            let arm = vec2(-5.0 * dir, 5.0);
            ui.painter().line(vec![tip + arm, tip, tip + vec2(arm.x, -arm.y)], Stroke::new(1.6, col));
            if on && resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                page = dir;
            }
        }
    }
    if page != 0.0 {
        // By whole cards, keeping one from before in view.
        let by = fit.saturating_sub(1).max(1) as f32;
        to = (((to / step).round() + page * by) * step).clamp(0.0, most);
    }
    let wheel = if ui.rect_contains_pointer(row) { ui.input(|i| i.smooth_scroll_delta.x) } else { 0.0 };
    if wheel != 0.0 {
        to = (to - wheel).clamp(0.0, most);
        x = Spring::at(to);
    }
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    if x.pull(to, 220.0, 30.0, dt) {
        ui.ctx().request_repaint();
    }
    ui.data_mut(|d| d.insert_temp(id, (x, to)));
    x.x.round()
}

#[derive(Clone, Copy, Default)]
pub(crate) struct ListOpts<'a> {
    /// Say which album each song is from, where there's room.
    pub(crate) album: bool,
    pub(crate) art: bool,
    /// Songs can be moved and removed (a playlist the user may change).
    pub(crate) edit: bool,
    /// Show only so many; the rest still plays after them. Zero shows all.
    pub(crate) first: usize,
    /// Who the page is about: songs by nobody else don't say who they're by.
    pub(crate) by: &'a [model::ArtistRef],
}
