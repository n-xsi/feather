//! The player: a bar along the bottom, with the song's progress on its top edge.

use crate::ui::*;

impl App {
    /// Song on the left, transport in the middle, everything else on the right. Narrow windows
    /// keep what's needed most.
    pub(crate) fn player_bar(&mut self, ui: &mut Ui, bar: Rect) {
        ui.painter().rect_filled(bar, R_PAGE, tone().page);
        let (roomy, small) = (bar.width() >= 960.0, bar.width() < 680.0);
        let track = self.pb.track.clone();
        let cy = bar.center().y + 1.0;
        if self.pb.playing {
            ui.ctx().request_repaint_after(Duration::from_millis(250));
        }

        // The transport, in the middle of the bar, or at its end where there's no middle. It makes
        // way for the song's name, as far as the buttons on the right let it.
        let left = bar.left() + 16.0;
        let half = if small { 0.0 } else { 122.0 };
        let cx = if small {
            bar.right() - 126.0
        } else {
            bar.center().x.max((left + 252.0 + half).min(bar.right() - 180.0 - half))
        };
        self.transport(ui, pos2(cx, cy), !small);

        // From the right edge inwards.
        let mut x = bar.right() - 34.0;
        let mut place = |w: f32| {
            let c = x;
            x -= w;
            pos2(c, cy)
        };
        if !small {
            let c = place(38.0);
            if icon_btn(ui, c, 36.0, ic::FULLSCREEN, 14.5, false, "Full-screen player", Id::unique("bar-full"))
                .clicked()
            {
                self.acts.push(Act::Immersive(true));
            }
        }
        // Up next is a column of its own; without room for that, a page.
        let c = place(38.0);
        let on_page = self.route == Route::Queue;
        let open = on_page || self.has_column();
        let tip = match (on_page, open) {
            (true, _) => "Close the queue",
            (_, true) => "Hide up next",
            (_, false) if self.fit == Fit::Slim => "Queue",
            _ => "Show up next",
        };
        if icon_btn(ui, c, 36.0, ic::QUEUE, 14.5, open, tip, Id::unique("bar-queue")).clicked() {
            self.toggle_next();
        }
        if !small {
            let on = self.route == Route::Lyrics;
            let tip = if on { "Close lyrics" } else { "Lyrics" };
            let c = place(40.0);
            if icon_btn(ui, c, 36.0, ic::LYRICS, 14.5, on, tip, Id::unique("bar-lyrics")).clicked() {
                self.acts.push(if on { Act::Back } else { Act::Go(Route::Lyrics) });
            }
            let slider_w = if roomy { 96.0 } else { 0.0 };
            let left = x + 18.0 - slider_w;
            self.volume(
                ui,
                pos2(left - if roomy { 22.0 } else { 18.0 }, cy),
                Rect::from_min_size(pos2(left, cy - 9.0), vec2(slider_w, 18.0)),
            );
            if let Some(t) = &track {
                // How far in, and how long it is.
                let dur = t.duration_ms;
                let pos = self.seek_drag.map_or(self.pb.position_now(), |f| (f * dur as f32) as u64);
                let text = format!("{} / {}", model::fmt_ms(pos), model::fmt_ms(dur));
                let right = left - if roomy { 52.0 } else { 44.0 };
                if right - 84.0 > cx + half {
                    ui.painter().text(pos2(right, cy), Align2::RIGHT_CENTER, text, digits(12.5), tone().dim);
                }
            }
        }

        let room = if small { cx - 78.0 } else { cx - half - 22.0 };
        self.song_on_now(ui, Rect::from_min_max(pos2(left, cy - 26.0), pos2(room, cy + 26.0)), &track);
        self.seek_line(ui, bar, track.as_ref().map_or(0, |t| t.duration_ms));
    }

    /// The cover, which opens the full-screen player, the song and its heart.
    fn song_on_now(&mut self, ui: &mut Ui, r: Rect, track: &Option<Track>) {
        let a = Rect::from_min_size(r.min, vec2(52.0, 52.0));
        let px = (a.width() * ui.ctx().pixels_per_point()) as u32;
        let img = track.as_ref().and_then(|t| t.image(px));
        art(ui, a, img.as_deref(), 9, ic::NOTE);
        let x = a.right() + 14.0;
        let Some(t) = track else {
            let (y1, y2) = two_lines(r.center().y, 14.0, 12.5);
            ui.painter().text(pos2(x, y1), Align2::LEFT_TOP, "Nothing playing", semi(14.0), TEXT);
            let g = line_galley(ui, idle_message(&self.engine.state), body(12.5), tone().dim, r.right() - x);
            ui.painter().galley(pos2(x, y2), g, TEXT);
            return;
        };
        let id = Id::unique("bar-cover");
        let resp = ui.interact(a, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let lit = hover_t(ui, id, resp.hovered());
        if lit > 0.0 {
            ui.painter().rect_filled(a, 9, Color32::from_black_alpha((130.0 * lit) as u8));
            let col = TEXT.gamma_multiply(lit);
            ui.painter().text(a.center(), Align2::CENTER_CENTER, ic::FULLSCREEN, icon(16.0), col);
        }
        describe(&resp, "Full-screen player");
        if resp.on_hover_text("Full-screen player").clicked() {
            self.acts.push(Act::Immersive(true));
        }

        let liked = self.liked(t, "");
        let tw = r.right() - x - if liked.is_some() { 40.0 } else { 0.0 };
        let (y1, y2) = two_lines(r.center().y, 14.0, 12.5);
        let g = line_galley(ui, &t.name, semi(14.0), TEXT, tw);
        let title = Rect::from_min_size(pos2(x, y1), g.size());
        ui.painter().galley(title.min, g, TEXT);
        if let Some(al) = t.album.as_ref().filter(|a| !a.id.is_empty()) {
            let resp = ui.interact(title, Id::unique("bar-title"), Sense::click());
            if resp.hovered() {
                ui.painter().hline(title.x_range(), title.bottom(), Stroke::new(1.0, TEXT));
            }
            if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                self.acts.push(Act::Go(Route::Album(al.id.clone())));
            }
        }
        self.artist_links(ui, &t.artists, pos2(x, y2), tw, body(12.5), tone().dim, Id::unique("bar-artists"));
        if let Some(on) = liked {
            let by = text_width(ui, &t.artist_line(), body(12.5)).min(tw);
            let hx = x + title.width().max(by) + 24.0;
            self.heart(ui, pos2(hx, r.center().y), &t.id, on, Id::unique("bar-heart"));
        }
    }

    /// Previous, play and next around `c`; with room, shuffle and repeat too.
    fn transport(&mut self, ui: &mut Ui, c: Pos2, all: bool) {
        let on = self.pb.track.is_some();
        ui.scope(|ui| {
            if !on {
                ui.disable();
            }
            let step = if all { 52.0 } else { 46.0 };
            let at = |dx: f32| c + vec2(dx, 0.0);
            if icon_btn(ui, at(-step), 38.0, ic::PREV, 16.0, on, "Previous", Id::unique("bar-prev")).clicked() {
                self.acts.push(Act::Cmd(Cmd::Prev));
            }
            if icon_btn(ui, at(step), 38.0, ic::NEXT, 16.0, on, "Next", Id::unique("bar-next")).clicked() {
                self.acts.push(Act::Cmd(Cmd::Next));
            }
            self.play_ring(ui, c);
        });
        if !all {
            return;
        }
        let (rg, tip, next) = match self.pb.repeat {
            Repeat::Off => (ic::REPEAT_ALL, "Repeat all", Repeat::All),
            Repeat::All => (ic::REPEAT_ALL, "Repeat this song", Repeat::One),
            Repeat::One => (ic::REPEAT_ONE, "Turn repeat off", Repeat::Off),
        };
        let shuffle = self.pb.shuffle;
        let repeat = self.pb.repeat != Repeat::Off;
        let c1 = c - vec2(102.0, 0.0);
        let tip1 = if shuffle { "Turn shuffle off" } else { "Turn shuffle on" };
        if icon_btn(ui, c1, 36.0, ic::SHUFFLE, 14.5, shuffle, tip1, Id::unique("bar-shuffle")).clicked() {
            self.acts.push(Act::Cmd(Cmd::Shuffle(!shuffle)));
        }
        let c2 = c + vec2(102.0, 0.0);
        if icon_btn(ui, c2, 36.0, rg, 14.5, repeat, tip, Id::unique("bar-repeat")).clicked() {
            self.acts.push(Act::Cmd(Cmd::Repeat(next)));
        }
        for (on, c) in [(shuffle, c1), (repeat, c2)] {
            if on {
                ui.painter().circle_filled(c + vec2(0.0, 14.0), 2.0, tone().live);
            }
        }
    }

    /// Play or pause: a ring that fills under the pointer.
    fn play_ring(&mut self, ui: &mut Ui, c: Pos2) {
        const R: f32 = 21.0;
        let id = Id::unique("bar-play");
        let resp = ui.interact(Rect::from_center_size(c, Vec2::splat(R * 2.0)), id, Sense::click());
        let t = hover_t(ui, id, resp.hovered());
        if t > 0.0 {
            ui.painter().circle_filled(c, R, TEXT.gamma_multiply(t));
        }
        ui.painter().circle_stroke(c, R - 0.8, Stroke::new(1.6, TEXT));
        let ink = lerp_color(TEXT, INK, t);
        if self.pb.loading && self.pb.playing {
            spinner(ui.painter(), c, 8.0, ui.input(|i| i.time), ink);
            ui.ctx().request_repaint_after(Duration::from_millis(30));
        } else {
            play_glyph(ui.painter(), c, 12.0, self.pb.playing, ink);
        }
        let tip = if self.pb.playing { "Pause" } else { "Play" };
        describe(&resp, tip);
        if resp.on_hover_cursor(CursorIcon::PointingHand).clicked() {
            self.acts.push(Act::Cmd(Cmd::TogglePause));
        }
    }

    /// The song's progress along the bar's top edge. Click or drag to seek; under the pointer it
    /// says which moment that would be.
    fn seek_line(&mut self, ui: &mut Ui, bar: Rect, dur: u64) {
        let inset = R_PAGE as f32;
        let (l, r, y) = (bar.left() + inset, bar.right() - inset, bar.top());
        let id = Id::unique("seek");
        let hit = Rect::from_min_max(pos2(l - 4.0, y - 8.0), pos2(r + 4.0, y + 8.0));
        let sense = if dur > 0 { Sense::click_and_drag() } else { Sense::hover() };
        let resp = ui.interact(hit, id, sense);
        let at = resp.interact_pointer_pos().or(resp.hover_pos()).map(|p| ((p.x - l) / (r - l)).clamp(0.0, 1.0));
        if dur > 0 {
            if resp.is_pointer_button_down_on() || resp.dragged() {
                self.seek_drag = at.or(self.seek_drag);
            }
            if resp.drag_stopped() || resp.clicked() {
                if let Some(f) = self.seek_drag.take().or(at) {
                    self.acts.push(Act::Cmd(Cmd::Seek((f * dur as f32) as u64)));
                }
            }
        }
        let now = if dur > 0 { self.pb.position_now() as f32 / dur as f32 } else { 0.0 };
        let f = self.seek_drag.unwrap_or(now).clamp(0.0, 1.0);
        let hot = dur > 0 && (resp.hovered() || resp.dragged());
        let t = hover_t(ui, id, hot);
        let h = 3.0 + 2.0 * t;
        let p = ui.painter();
        let line = |a: f32, b: f32| Rect::from_min_max(pos2(a, y - h / 2.0), pos2(b, y + h / 2.0));
        let knob = l + (r - l) * f;
        p.rect_filled(line(l, r), h / 2.0, tone().lifted);
        p.rect_filled(line(l, knob), h / 2.0, tone().live);
        if t > 0.0 {
            p.circle_filled(pos2(knob, y), 6.5 * t, TEXT);
        }
        if let Some(f) = at.filter(|_| hot) {
            let g = p.layout_no_wrap(model::fmt_ms((f * dur as f32) as u64), digits(12.5), TEXT);
            let c = pos2((l + (r - l) * f).clamp(l + 20.0, r - 20.0), y - 24.0);
            let back = Rect::from_center_size(c, g.size() + vec2(18.0, 10.0));
            p.rect_filled(back, 7, tone().lifted);
            p.galley(c - g.size() / 2.0, g, TEXT);
        }
        let _ = resp.on_hover_cursor(CursorIcon::PointingHand);
    }

    /// Mute button centred on `at`, and a slider in `line` if that has room. The wheel works on both.
    fn volume(&mut self, ui: &mut Ui, at: Pos2, line: Rect) {
        let v = self.pb.volume;
        let tip = if v > 0.001 { "Mute" } else { "Unmute" };
        let mute = icon_btn(ui, at, 36.0, volume_glyph(v), 14.5, false, tip, Id::unique("bar-mute"));
        if mute.clicked() {
            self.run_action(Action::Mute);
        }
        let mut over = mute.hovered();
        if line.width() > 0.0 {
            let id = Id::unique("bar-volume");
            let resp = ui.interact(line, id, Sense::click_and_drag()).on_hover_cursor(CursorIcon::PointingHand);
            if resp.is_pointer_button_down_on() || resp.dragged() {
                if let Some(p) = resp.interact_pointer_pos() {
                    self.set_volume((p.x - line.left()) / line.width());
                }
            }
            over |= resp.hovered();
            let t = hover_t(ui, id, resp.hovered() || resp.dragged());
            let (y, p) = (line.center().y, ui.painter());
            let bar = |w: f32| Rect::from_min_size(pos2(line.left(), y - 2.0), vec2(w, 4.0));
            let w = line.width() * self.pb.volume.clamp(0.0, 1.0);
            p.rect_filled(bar(line.width()), 2, tone().lifted);
            p.rect_filled(bar(w), 2, lerp_color(tone().dim, TEXT, t));
            if t > 0.0 {
                p.circle_filled(pos2(line.left() + w, y), 6.0 * t, TEXT);
            }
        }
        let wheel = if over { ui.ctx().input(|i| i.smooth_scroll_delta.y) } else { 0.0 };
        if wheel != 0.0 {
            self.set_volume(self.pb.volume + wheel / 600.0);
        }
    }

    pub(crate) fn set_volume(&mut self, v: f32) {
        let v = v.clamp(0.0, 1.0);
        if (v - self.pb.volume).abs() > 0.002 || (v != self.pb.volume && (v == 0.0 || v == 1.0)) {
            self.pb.volume = v;
            self.acts.push(Act::Cmd(Cmd::Volume(v)));
        }
    }

    /// Readable name for a playback context key.
    pub(crate) fn context_title(&self, key: &str) -> String {
        if key == "liked" {
            return "Liked Songs".into();
        }
        if key == "history" {
            return "Recently played".into();
        }
        if let Some(c) = self.colls.get(key) {
            return c.title.clone();
        }
        if let Some(id) = key.strip_prefix("playlist:") {
            if let Some(p) = self.library.iter().find(|p| p.id == id) {
                return p.name.clone();
            }
        }
        if let Some(a) = self.artists.get(key) {
            return a.artist.name.clone();
        }
        String::new()
    }
}

pub(crate) fn volume_glyph(v: f32) -> &'static str {
    match v {
        v if v <= 0.001 => ic::MUTE,
        v if v < 0.33 => ic::VOL1,
        v if v < 0.66 => ic::VOL2,
        _ => ic::VOL3,
    }
}
