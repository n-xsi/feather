//! Playlist, album and Liked Songs pages: what it is on the left, which stays while its songs
//! scroll past on the right.

use crate::ui::*;

/// The least width with room for the songs beside the cover.
const BESIDE: f32 = 720.0;

impl App {
    pub(crate) fn page_collection(&mut self, ui: &mut Ui, key: &str) {
        let Some(c) = self.colls.remove(key) else {
            return bones(ui);
        };
        let album = c.kind == Some(Kind::Album);
        // An album's own details travel with its tracks.
        let al = c.tracks.iter().find_map(|t| t.album.clone()).filter(|_| album).unwrap_or_default();
        let artist = c.artists.first().filter(|a| album && !a.id.is_empty()).cloned();
        // Load the artist too, for their other releases.
        if let Some(a) = &artist {
            let ak = format!("artist:{}", a.id);
            if !self.artists.contains_key(&ak) && self.requested.insert(ak) {
                self.be.send(Cmd::Artist(a.id.clone()));
            }
        }

        let w = ui.available_width();
        let origin = ui.cursor().min;
        let info = Info::of(&c, &al, self.me.as_ref().map_or("", |m| &m.display_name));
        if w >= BESIDE {
            let side_w = (w * 0.29).clamp(228.0, 320.0).floor();
            let list = Rect::from_min_max(pos2(origin.x + side_w + 40.0, origin.y), pos2(origin.x + w, f32::INFINITY));
            let songs = ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| {
                self.collection_songs(ui, key, &c, &al);
            });
            let end = songs.response.rect.bottom();
            let h = self.collection_side(ui, key, &c, &info, Rect::from_min_max(origin, pos2(origin.x + side_w, end)));
            ui.advance_cursor_after_rect(Rect::from_min_size(origin, vec2(w, h.max(end - origin.y))));
        } else {
            self.collection_top(ui, key, &c, &info);
            ui.add_space(24.0);
            self.collection_songs(ui, key, &c, &al);
        }

        if let Some(a) = &artist {
            let more: Vec<Album> = self
                .artists
                .get(&format!("artist:{}", a.id))
                .map(|p| {
                    let mut v: Vec<Album> = p
                        .albums
                        .iter()
                        .filter(|x| x.album_group != "appears_on" && x.id != c.id && x.name != c.title)
                        .cloned()
                        .collect();
                    v.sort_by(|x, y| y.release_date.cmp(&x.release_date));
                    v
                })
                .unwrap_or_default();
            if !more.is_empty() {
                ui.add_space(44.0);
                if section_head(ui, &format!("More by {}", a.name), Some("Discography")) {
                    self.artist_view = ArtistView::on_tab(&a.id, "discography");
                    self.acts.push(Act::Go(Route::Artist(a.id.clone())));
                }
                self.shelf(ui, &more, |s, ui, rect, _i, x| s.release_card(ui, rect, x));
            }
        }
        self.colls.insert(key.to_owned(), c);
    }

    fn collection_songs(&mut self, ui: &mut Ui, key: &str, c: &Collection, al: &Album) {
        let album = c.kind == Some(Kind::Album);
        if c.tracks.is_empty() && c.complete {
            return match c.kind {
                Some(Kind::Liked) => empty(ui, "No liked songs yet", "Click a song's heart, and it shows up here."),
                Some(Kind::Album) => empty(ui, "No songs here", "Spotify lists none for this album."),
                _ => empty(ui, "No songs yet", "Right-click any song and choose Add to playlist."),
            };
        }
        let by = if album { &c.artists[..] } else { &[] };
        let edit = c.kind == Some(Kind::Playlist) && c.complete && self.can_edit(&c.id);
        self.track_list(ui, key, &c.tracks, ListOpts { album: !album, art: !album, edit, first: 0, by });
        if !c.complete {
            bone_rows(ui, 3);
        }
        // Release details, small, like the back of a sleeve.
        let date = long_date(&al.release_date);
        let released = if date.is_empty() { String::new() } else { format!("Released {date}") };
        let lines: Vec<&str> = [released.as_str(), &al.label].into_iter().filter(|s| !s.is_empty()).collect();
        if !lines.is_empty() {
            ui.add_space(18.0);
            for line in lines {
                let g = line_galley(ui, line, body(12.5), tone().faint, ui.available_width() - 16.0);
                let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), g.size().y), Sense::hover());
                ui.painter().galley(r.min + vec2(16.0, 0.0), g, TEXT);
            }
        }
    }

    /// The left side of the page, inside `r`: it stays below the page's top row until the songs
    /// end. Returns how high it is.
    fn collection_side(&mut self, ui: &mut Ui, key: &str, c: &Collection, info: &Info, r: Rect) -> f32 {
        let w = r.width();
        let view = ui.clip_rect();
        let stay = view.top() + TOP_H + 6.0;
        let title = wrap_galley(ui, &c.title, heavy(title_size(ui, &c.title, w)), TEXT, w, 3);
        let facts = wrap_galley(ui, &info.facts, body(13.5), tone().dim, w, 3);
        let about = wrap_galley(ui, &c.description, body(13.5), tone().dim, w, 4);
        let by = if info.by.is_empty() { 0.0 } else { 23.0 };
        let about_h = if c.description.is_empty() { 0.0 } else { 12.0 + about.size().y };
        let text = title.size().y + 8.0 + by + facts.size().y + about_h;
        // The cover takes what a short window leaves.
        let room = view.bottom() - 26.0 - stay - text - 18.0 - 20.0 - 44.0;
        let d = w.min(room).max(120.0).floor();
        let h = d + 18.0 + text + 20.0 + 44.0;
        // (Too tall for the window, it scrolls until its end shows, and stays there.)
        let pin = stay.min(view.bottom() - 26.0 - h);
        let mut at = pos2(r.left(), pin.min(r.bottom() - h).max(r.top()));
        if at.y == stay {
            self.still = r.right() + 34.0;
        }

        self.sleeve(ui, Rect::from_min_size(at, vec2(d, d)), key, c);
        at.y += d + 18.0;
        let th = title.size().y;
        ui.painter().galley(pos2(at.x - 1.0, at.y), title, TEXT);
        at.y += th + 8.0;
        if by > 0.0 {
            self.artist_links(ui, &info.by, at, w, semi(14.5), TEXT, Id::unique(("by", key)));
            at.y += by;
        }
        let fh = facts.size().y;
        ui.painter().galley(at, facts, TEXT);
        at.y += fh;
        if about_h > 0.0 {
            ui.painter().galley(pos2(at.x, at.y + 12.0), about, TEXT);
            at.y += about_h;
        }
        at.y += 20.0;
        self.collection_buttons(ui, at, key, c);
        h
    }

    /// The same above the songs, for narrow pages.
    fn collection_top(&mut self, ui: &mut Ui, key: &str, c: &Collection, info: &Info) {
        let w = ui.available_width();
        let at = ui.cursor().min;
        let d = (w * 0.3).clamp(96.0, 168.0).floor();
        let (x, tw) = (at.x + d + 22.0, w - d - 22.0);
        let title = wrap_galley(ui, &c.title, heavy(title_size(ui, &c.title, tw)), TEXT, tw, 2);
        let facts = wrap_galley(ui, &info.facts, body(13.5), tone().dim, tw, 3);
        let by = if info.by.is_empty() { 0.0 } else { 23.0 };
        let text = title.size().y + 6.0 + by + facts.size().y;
        let h = d.max(text + 18.0 + 44.0);
        self.sleeve(ui, Rect::from_min_size(at, vec2(d, d)), key, c);
        let mut y = at.y + (h - text - 62.0) / 2.0;
        let th = title.size().y;
        ui.painter().galley(pos2(x - 1.0, y), title, TEXT);
        y += th + 6.0;
        if by > 0.0 {
            self.artist_links(ui, &info.by, pos2(x, y), tw, semi(14.5), TEXT, Id::unique(("by", key)));
            y += by;
        }
        let fh = facts.size().y;
        ui.painter().galley(pos2(x, y), facts, TEXT);
        self.collection_buttons(ui, pos2(x, y + fh + 18.0), key, c);
        ui.allocate_space(vec2(w, h));
        if !c.description.is_empty() {
            ui.add_space(14.0);
            ui.label(wrap_galley(ui, &c.description, body(13.5), tone().dim, w, 12));
        }
    }

    fn collection_buttons(&mut self, ui: &mut Ui, at: Pos2, key: &str, c: &Collection) {
        let none = c.tracks.is_empty() && c.complete;
        let x = if none { at.x - 4.0 } else { self.play_buttons(ui, at, key, &c.tracks) };
        let more = more_btn(ui, pos2(x + 18.0, at.y + 22.0), tone().dim, Id::unique(("page-more", key)));
        egui::Popup::menu(&more).show(|ui| self.place_menu(ui, key));
    }

    /// The cover. While its songs play, the record is halfway out of it.
    fn sleeve(&mut self, ui: &mut Ui, r: Rect, key: &str, c: &Collection) {
        let here = self.is_ctx(key);
        let id = Id::unique(("record", key));
        let out = smooth(ui.ctx().animate_bool_with_time(id, here && self.pb.playing, 0.45));
        if out > 0.0 {
            let x = r.right() - r.width() * 0.47 + (r.width() * 0.12).min(26.0) * out;
            record(ui.painter(), pos2(x, r.center().y), r.width() * 0.47);
        }
        if c.kind == Some(Kind::Liked) {
            liked_art(ui.painter(), r, R_CARD);
        } else {
            let glyph = if c.kind == Some(Kind::Album) { ic::ALBUM } else { ic::LIST };
            art(ui, r, c.image.as_deref(), R_CARD, glyph);
        }
    }
}

/// What a page says under its title.
struct Info {
    by: Vec<model::ArtistRef>,
    facts: String,
}

impl Info {
    /// `me` is the user's name: their own playlists don't say whose they are.
    fn of(c: &Collection, al: &Album, me: &str) -> Self {
        let dur: u64 = c.tracks.iter().map(|t| t.duration_ms).sum();
        let count = (c.total as usize).max(c.tracks.len());
        let mut facts = plural(count, "song");
        if c.complete && dur > 0 {
            facts = format!("{facts}, {}", fmt_length(dur));
        }
        let by = match c.kind {
            Some(Kind::Album) => {
                let kind = match al.album_type.as_str() {
                    "single" if c.tracks.len() > 3 => "EP",
                    "single" => "Single",
                    "compilation" => "Compilation",
                    _ => "Album",
                };
                let year = if c.year.is_empty() { String::new() } else { format!(" from {}", c.year) };
                facts = format!("{kind}{year}\n{facts}");
                c.artists.clone()
            }
            Some(Kind::Playlist) if !c.owner.is_empty() && c.owner != me => {
                vec![model::ArtistRef { id: String::new(), name: format!("By {}", c.owner) }]
            }
            _ => Vec::new(),
        };
        Info { by, facts }
    }
}

/// Long titles are set a little smaller.
fn title_size(ui: &Ui, title: &str, w: f32) -> f32 {
    if text_width(ui, title, heavy(30.0)) <= w * 1.6 { 30.0 } else { 24.0 }
}

/// A record, as it looks from above.
fn record(p: &Painter, c: Pos2, r: f32) {
    let t = tone();
    p.circle_filled(c, r, lerp_color(t.frame[1], Color32::BLACK, 0.25));
    for k in 0..6 {
        p.circle_stroke(c, r * (0.95 - k as f32 * 0.075), Stroke::new(1.0, t.raised.gamma_multiply(0.8)));
    }
    p.circle_filled(c, r * 0.36, t.live);
}

/// The page's shapes while it loads.
fn bones(ui: &mut Ui) {
    let w = ui.available_width();
    let o = ui.cursor().min;
    if w < BESIDE {
        let d = (w * 0.3).clamp(96.0, 168.0);
        bone(ui, Rect::from_min_size(o, vec2(d, d)), R_CARD);
        bone(ui, Rect::from_min_size(o + vec2(d + 22.0, 14.0), vec2(w * 0.4, 24.0)), 8);
        ui.add_space(d + 24.0);
        return bone_rows(ui, 6);
    }
    let d = (w * 0.29).clamp(228.0, 320.0);
    bone(ui, Rect::from_min_size(o, vec2(d, d)), R_CARD);
    bone(ui, Rect::from_min_size(o + vec2(0.0, d + 22.0), vec2(d * 0.7, 24.0)), 8);
    bone(ui, Rect::from_min_size(o + vec2(0.0, d + 60.0), vec2(d * 0.45, 12.0)), 6);
    let list = Rect::from_min_max(o + vec2(d + 40.0, 0.0), pos2(o.x + w, f32::INFINITY));
    ui.scope_builder(egui::UiBuilder::new().max_rect(list), |ui| bone_rows(ui, 9));
}

/// "41 min" or "1 hr 12 min".
fn fmt_length(ms: u64) -> String {
    let m = (ms + 30_000) / 60_000;
    if m >= 60 { format!("{} hr {} min", m / 60, m % 60) } else { format!("{m} min") }
}

/// "2026-07-31" as "July 31, 2026"; a bare year stays as it is.
fn long_date(d: &str) -> String {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    let mut it = d.split('-');
    match (it.next(), it.next().and_then(|m| m.parse::<usize>().ok()), it.next().and_then(|x| x.parse::<u32>().ok())) {
        (Some(y), Some(m), Some(day)) if (1..=12).contains(&m) => format!("{} {day}, {y}", MONTHS[m - 1]),
        (Some(y), Some(m), None) if (1..=12).contains(&m) => format!("{} {y}", MONTHS[m - 1]),
        (Some(y), _, _) => y.to_owned(),
        _ => String::new(),
    }
}
