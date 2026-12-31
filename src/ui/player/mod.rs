//! The player: a bar along the bottom, with the song's progress on its top edge.

mod seek;
mod transport;
mod volume;

pub use volume::{slid_to, volume_glyph};

use crate::ui::{device::idle_message, links::Names, prelude::*, rows::album_route};

impl App {
    /// The song on the left, the transport in the middle, everything else on the right. Narrow
    /// windows keep what's needed most.
    pub fn player_bar(&mut self, ui: &mut Ui, bar: Rect) {
        ui.painter().rect_filled(bar, R_PAGE, tone().page);
        if self.pb.playing {
            ui.ctx().request_repaint_after(Duration::from_millis(250));
        }
        // The transport is in the middle of the bar, or at its end where there's no middle. It makes
        // way for the song's name, as far as the buttons on the right let it.
        let small = bar.width() < 680.0;
        let half = if small { 56.0 } else { 122.0 };
        let (left, cy) = (bar.left() + 16.0, bar.center().y + 1.0);
        let x = if small {
            bar.right() - 126.0
        } else {
            bar.center().x.max((left + 252.0 + half).min(bar.right() - 180.0 - half))
        };
        self.transport(ui, pos2(x, cy), !small);
        self.bar_end(ui, bar, small, x + half);

        let track = self.pb.track.clone();
        let song = Rect::from_min_max(pos2(left, cy - 26.0), pos2(x - half - 22.0, cy + 26.0));
        self.song_on_now(ui, song, track.as_ref());
        self.seek_line(ui, bar, track.as_ref().map_or(0, |t| t.duration_ms));
    }

    /// The end of the bar: from its right edge inwards, the full-screen player, what plays next,
    /// lyrics and the volume, and how far the song is if that fits after `start`. Small windows keep
    /// what plays next.
    fn bar_end(&mut self, ui: &mut Ui, bar: Rect, small: bool, start: f32) {
        let (x, cy) = (bar.right() - 34.0, bar.center().y + 1.0);
        if small {
            return self.next_button(ui, pos2(x, cy));
        }
        let (c, id) = (pos2(x, cy), Id::unique("bar-full"));
        if icon_btn(ui, c, 36.0, (ic::FULLSCREEN, 14.5), false, "Full-screen player", id).clicked() {
            self.acts.push(Act::Stage(true));
        }
        self.next_button(ui, pos2(x - 38.0, cy));
        self.lyrics_button(ui, pos2(x - 76.0, cy));
        // Only wide bars have a slider beside the mute button.
        let (slider, mute, time) = if bar.width() >= 960.0 { (96.0, 22.0, 52.0) } else { (0.0, 18.0, 44.0) };
        let x = x - 98.0 - slider;
        self.volume(ui, pos2(x - mute, cy), Rect::from_min_size(pos2(x, cy - 9.0), vec2(slider, 18.0)));
        if x - time - 84.0 > start {
            self.song_time(ui, pos2(x - time, cy));
        }
    }

    /// What plays next is a column of its own; without room for that, a page.
    fn next_button(&mut self, ui: &mut Ui, c: Pos2) {
        let on_page = self.nav.route == Route::Queue;
        let open = on_page || self.has_column();
        let tip = match (on_page, open) {
            (true, _) => "Close the queue",
            (_, true) => "Hide up next",
            (_, false) if self.fit == Fit::Slim => "Queue",
            _ => "Show up next",
        };
        if icon_btn(ui, c, 36.0, (ic::QUEUE, 14.5), open, tip, Id::unique("bar-queue")).clicked() {
            self.toggle_next();
        }
    }

    fn lyrics_button(&mut self, ui: &mut Ui, c: Pos2) {
        let on = self.nav.route == Route::Lyrics;
        let tip = if on { "Close lyrics" } else { "Lyrics" };
        if icon_btn(ui, c, 36.0, (ic::LYRICS, 14.5), on, tip, Id::unique("bar-lyrics")).clicked() {
            self.acts.push(if on { Act::Back } else { Act::Go(Route::Lyrics) });
        }
    }

    /// How far in the song is, and how long it is, ending at `right`.
    fn song_time(&self, ui: &Ui, right: Pos2) {
        let Some(t) = &self.pb.track else { return };
        let dur = t.duration_ms;
        let at = self.seek_drag.map_or(self.pb.position_now(), |f| (f * dur as f32) as u64);
        let text = format!("{} / {}", model::fmt_ms(at), model::fmt_ms(dur));
        ui.painter().text(right, Align2::RIGHT_CENTER, text, digits(12.5), tone().dim);
    }

    /// The cover, the song and its heart.
    fn song_on_now(&mut self, ui: &mut Ui, r: Rect, track: Option<&Track>) {
        let cover = Rect::from_min_size(r.min, vec2(52.0, 52.0));
        let px = (cover.width() * ui.ctx().pixels_per_point()) as u32;
        art(ui, cover, track.and_then(|t| t.image(px)).as_deref(), 9, ic::NOTE);
        let x = cover.right() + 14.0;
        let (y1, y2) = two_lines(r.center().y, 14.0, 12.5);
        let Some(t) = track else {
            ui.painter().text(pos2(x, y1), Align2::LEFT_TOP, "Nothing playing", semi(14.0), TEXT);
            let g = line_galley(ui, idle_message(&self.engine.state), body(12.5), tone().dim, r.right() - x);
            ui.painter().galley(pos2(x, y2), g, TEXT);
            return;
        };
        self.cover_button(ui, cover);

        let liked = self.liked(t, "");
        let w = r.right() - x - if liked.is_some() { 40.0 } else { 0.0 };
        let g = line_galley(ui, &t.name, semi(14.0), TEXT, w);
        let title_w = g.size().x;
        self.page_link(ui, pos2(x, y1), g, album_route(t), Id::unique("bar-title"));
        let names = Names { font: body(12.5), color: tone().dim, max_w: w };
        self.artist_links(ui, pos2(x, y2), &t.artists, names, Id::unique("bar-artists"));
        if let Some(on) = liked {
            let by = text_width(ui, &t.artist_line(), body(12.5)).min(w);
            let c = pos2(x + title_w.max(by) + 24.0, r.center().y);
            self.heart(ui, c, &t.id, on, Id::unique("bar-heart"));
        }
    }

    /// The cover opens the full-screen player.
    fn cover_button(&mut self, ui: &mut Ui, cover: Rect) {
        let id = Id::unique("bar-cover");
        let resp = ui.interact(cover, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let lit = hover_t(ui, id, resp.hovered());
        if lit > 0.0 {
            ui.painter().rect_filled(cover, 9, Color32::from_black_alpha((130.0 * lit) as u8));
            let col = TEXT.gamma_multiply(lit);
            ui.painter().text(cover.center(), Align2::CENTER_CENTER, ic::FULLSCREEN, icon(16.0), col);
        }
        describe(&resp, "Full-screen player");
        if resp.on_hover_text("Full-screen player").clicked() {
            self.acts.push(Act::Stage(true));
        }
    }
}
