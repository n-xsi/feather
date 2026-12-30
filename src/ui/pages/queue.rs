//! The queue page (everything that plays next, to manage it) and the listening history.

use crate::history::Played;
use crate::ui::*;

/// Where a row of the queue page sits, which decides what can be done with it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Slot {
    Now,
    Queued(usize),
    Next(usize),
    Auto(usize),
}

impl App {
    pub(crate) fn page_queue(&mut self, ui: &mut Ui) {
        let queue = self.pb.queue.clone();
        let upcoming = self.pb.upcoming.clone();
        let autoplay = self.pb.autoplay.clone();
        let from = self.pb.context.as_deref().map(|k| self.context_title(k)).unwrap_or_default();
        let rest = self.pb.rest_total.max(upcoming.len());

        ui.spacing_mut().item_spacing.y = 0.0;
        page_title(ui, "Queue");
        let Some(now) = self.pb.track.clone() else {
            return empty(ui, "Nothing is playing", "Play something, and what comes next shows up here.");
        };
        section_head(ui, "Now playing", None);
        self.queue_line(ui, &now, Slot::Now);
        ui.add_space(30.0);

        let clear = if queue.is_empty() { None } else { Some("Clear queue") };
        if section_head(ui, "In your queue", clear) {
            self.pb.queue.clear();
            self.acts.push(Act::Cmd(Cmd::ClearQueue));
        }
        if queue.is_empty() {
            let how = "Songs you queue play before the rest of the list. Right-click any song to add it.";
            ui.label(egui::RichText::new(how).font(body(14.0)).color(tone().dim));
        } else {
            let mut rows = Vec::with_capacity(queue.len());
            let mut started = None;
            for (i, t) in queue.iter().enumerate() {
                let r = self.queue_line(ui, t, Slot::Queued(i));
                if r.drag_started() {
                    started = Some(i);
                }
                rows.push(r.rect);
            }
            if let Some((a, b)) = reorder(ui, &rows, started, "queue-page") {
                self.move_queued(a, b);
            }
        }
        ui.add_space(30.0);

        if !upcoming.is_empty() {
            let title = if from.is_empty() { "After that".to_owned() } else { format!("From {from}") };
            section_head(ui, &title, None);
            for (j, t) in upcoming.iter().enumerate() {
                self.queue_line(ui, t, Slot::Next(j));
            }
            if rest > upcoming.len() {
                ui.add_space(10.0);
                let more = format!("And {} after these", plural(rest - upcoming.len(), "song"));
                ui.label(egui::RichText::new(more).font(body(13.5)).color(tone().dim));
            }
            ui.add_space(30.0);
        }
        if !autoplay.is_empty() && (self.pb.radio || upcoming.is_empty()) {
            section_head(ui, "Similar songs", None);
            for (k, t) in autoplay.iter().enumerate() {
                self.queue_line(ui, t, Slot::Auto(k));
            }
        }
    }

    /// Move queue item `from` to position `to`, here right away and in the player.
    pub(crate) fn move_queued(&mut self, from: usize, to: usize) {
        if from < self.pb.queue.len() && from != to {
            let t = self.pb.queue.remove(from);
            self.pb.queue.insert(to.min(self.pb.queue.len()), t);
        }
        self.acts.push(Act::Cmd(Cmd::QueueMoveTo(from, to)));
    }

    fn queue_line(&mut self, ui: &mut Ui, t: &Track, slot: Slot) -> Response {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
        let id = Id::unique(("queue-line", format!("{slot:?}")));
        let queued = matches!(slot, Slot::Queued(_));
        let resp = ui.interact(rect, id, if queued { Sense::click_and_drag() } else { Sense::click() });
        if !ui.is_rect_visible(rect) {
            return resp;
        }
        let menu = id.with("menu");
        let menu_open = resp.context_menu_opened() || egui::Popup::is_id_open(ui.ctx(), menu);
        let look = RowLook {
            lead: match slot {
                Slot::Now => String::new(),
                Slot::Queued(i) | Slot::Next(i) | Slot::Auto(i) => (i + 1).to_string(),
            },
            art: true,
            side: album_of(t),
            liked: self.liked(t, ""),
            now: (slot == Slot::Now).then_some(self.pb.playing),
            off: false,
            grip: queued,
            known: false,
            cross: match slot {
                Slot::Queued(_) => Some("Remove from queue"),
                Slot::Next(_) => Some("Skip this one"),
                _ => None,
            },
            lit: (hover_ok(ui) && ui.rect_contains_pointer(rect)) || menu_open || resp.dragged(),
        };
        let hits = self.song_row(ui, rect, id, t, look);
        if hits.play || resp.double_clicked() {
            self.acts.push(match slot {
                Slot::Now => Act::Cmd(Cmd::TogglePause),
                Slot::Queued(i) => Act::Cmd(Cmd::JumpQueue(i)),
                Slot::Next(j) => Act::Cmd(Cmd::JumpNext(j)),
                Slot::Auto(_) => Act::Play { key: "radio".into(), tracks: vec![t.clone()], index: 0 },
            });
        }
        if hits.cross {
            self.drop_line(slot);
        }
        egui::Popup::menu(&hits.more).id(menu).show(|ui| self.queue_menu(ui, t, slot));
        resp.context_menu(|ui| self.queue_menu(ui, t, slot));
        resp
    }

    /// Take a song out of what plays next.
    fn drop_line(&mut self, slot: Slot) {
        match slot {
            Slot::Queued(i) if i < self.pb.queue.len() => {
                self.pb.queue.remove(i);
                self.acts.push(Act::Cmd(Cmd::Dequeue(i)));
            }
            Slot::Next(j) => self.acts.push(Act::Cmd(Cmd::RemoveNext(j))),
            _ => {}
        }
    }

    fn queue_menu(&mut self, ui: &mut Ui, t: &Track, slot: Slot) {
        let last = self.pb.queue.len().saturating_sub(1);
        let mut done = false;
        let mut item = |ui: &mut Ui, glyph: &str, label: &str| {
            let hit = menu_item(ui, glyph, label).clicked();
            done |= hit;
            hit
        };
        match slot {
            Slot::Now => {}
            Slot::Queued(i) => {
                if item(ui, ic::PLAY, "Play now") {
                    self.acts.push(Act::Cmd(Cmd::JumpQueue(i)));
                }
                if i > 0 && item(ui, ic::UP, "Move to top") {
                    self.move_queued(i, 0);
                }
                if i > 0 && item(ui, ic::UP, "Move up") {
                    self.move_queued(i, i - 1);
                }
                if i < last && item(ui, ic::DOWN, "Move down") {
                    self.move_queued(i, i + 1);
                }
                if i < last && item(ui, ic::DOWN, "Move to bottom") {
                    self.move_queued(i, last);
                }
                if item(ui, ic::CLOSE, "Remove from queue") {
                    self.drop_line(slot);
                }
            }
            Slot::Next(j) => {
                if item(ui, ic::PLAY, "Play now") {
                    self.acts.push(Act::Cmd(Cmd::JumpNext(j)));
                }
                if item(ui, ic::QUEUE, "Move to your queue") {
                    self.acts.push(Act::Cmd(Cmd::NextToQueue(j)));
                }
                if item(ui, ic::CLOSE, "Skip this one") {
                    self.drop_line(slot);
                }
            }
            Slot::Auto(_) => {
                if item(ui, ic::PLAY, "Play now") {
                    self.acts.push(Act::Play { key: "radio".into(), tracks: vec![t.clone()], index: 0 });
                }
                if item(ui, ic::ADD, "Add to queue") {
                    self.acts.push(Act::Cmd(Cmd::Enqueue(t.clone())));
                }
            }
        }
        if done {
            ui.close();
        }
        self.go_menu_items(ui, t);
        self.like_menu_item(ui, t, "");
    }

    pub(crate) fn page_history(&mut self, ui: &mut Ui) {
        if !self.history_asked {
            self.history_asked = true;
            self.be.send(Cmd::History);
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        page_title(ui, "Recently played");
        if self.history.is_empty() {
            let how = "Songs show up here after 30 seconds of playing. The list stays on this PC.";
            return empty(ui, "No songs yet", how);
        }

        let q = self.history_filter.trim().to_lowercase();
        let list: Vec<&Played> = self
            .history
            .iter()
            .filter(|p| {
                q.is_empty()
                    || p.track.name.to_lowercase().contains(&q)
                    || p.track.artists.iter().any(|a| a.name.to_lowercase().contains(&q))
                    || p.track.album.as_ref().is_some_and(|a| a.name.to_lowercase().contains(&q))
            })
            .collect();
        let tracks: Vec<Track> = list.iter().map(|p| p.track.clone()).collect();
        let ats: Vec<u64> = list.iter().map(|p| p.at).collect();
        let contexts: Vec<Option<String>> = list.iter().map(|p| p.context.clone()).collect();
        drop(list);

        let mut clear = false;
        ui.horizontal(|ui| {
            ui.set_min_height(36.0);
            if btn(ui, "Play all", Look::Soft, !tracks.is_empty()).clicked() {
                self.acts.push(Act::Play { key: "history".into(), tracks: tracks.clone(), index: 0 });
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Clearing takes a second click, within a few seconds.
                let armed_id = Id::unique("history-clear-armed");
                let now = ui.input(|i| i.time);
                let armed = ui.data(|d| d.get_temp::<f64>(armed_id)).is_some_and(|t| now - t < 4.0);
                let label = if armed { "Click again to clear" } else { "Clear history" };
                if btn(ui, label, Look::Soft, true).clicked() {
                    clear = armed;
                    ui.data_mut(|d| d.insert_temp(armed_id, if armed { f64::NEG_INFINITY } else { now }));
                }
                if armed {
                    ui.ctx().request_repaint_after(Duration::from_millis(500));
                }
                let w = ui.available_width().min(240.0);
                search_field(ui, &mut self.history_filter, "history", "Filter", w, 36.0, false);
            });
        });
        if clear {
            self.history.clear();
            self.be.send(Cmd::ClearHistory);
        }
        ui.add_space(22.0);
        if tracks.is_empty() {
            return empty(ui, "Nothing matches", "");
        }

        let today = chrono::Local::now().date_naive();
        let mut day = None;
        for i in 0..tracks.len() {
            let when = local_time(ats[i]);
            let d = when.map(|w| w.date_naive());
            if d != day || i == 0 {
                day = d;
                if i > 0 {
                    ui.add_space(26.0);
                }
                section_head(ui, &d.map(|d| day_label(d, today)).unwrap_or_default(), None);
            }
            let time = when.map(|w| w.format("%H:%M").to_string()).unwrap_or_default();
            self.history_line(ui, &tracks, i, time, contexts[i].as_deref(), ats[i]);
        }
    }

    fn history_line(&mut self, ui: &mut Ui, tracks: &[Track], i: usize, time: String, ctx: Option<&str>, at: u64) {
        let t = &tracks[i];
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
        if !ui.is_rect_visible(rect) {
            return;
        }
        let id = Id::unique(("history-line", at, i));
        let resp = ui.interact(rect, id, Sense::click());
        let menu = id.with("menu");
        let menu_open = resp.context_menu_opened() || egui::Popup::is_id_open(ui.ctx(), menu);
        // Where it was played from, or its album.
        let from = ctx.map(|k| (self.context_title(k), Route::from_key(k))).filter(|(s, _)| !s.is_empty());
        let now = (self.cur_uri().as_deref() == Some(t.uri.as_str())).then_some(self.pb.playing);
        let look = RowLook {
            lead: time,
            art: true,
            side: from.or_else(|| album_of(t)),
            liked: self.liked(t, ""),
            now,
            lit: (hover_ok(ui) && ui.rect_contains_pointer(rect)) || menu_open,
            ..Default::default()
        };
        let hits = self.song_row(ui, rect, id, t, look);
        if hits.play || resp.double_clicked() {
            self.acts.push(if now.is_some() && hits.play {
                Act::Cmd(Cmd::TogglePause)
            } else {
                Act::Play { key: "history".into(), tracks: tracks.to_vec(), index: i }
            });
        }
        egui::Popup::menu(&hits.more).id(menu).show(|ui| self.history_menu(ui, tracks, i, at));
        resp.context_menu(|ui| self.history_menu(ui, tracks, i, at));
    }

    fn history_menu(&mut self, ui: &mut Ui, tracks: &[Track], i: usize, at: u64) {
        let t = &tracks[i];
        if menu_item(ui, ic::PLAY, "Play").clicked() {
            self.acts.push(Act::Play { key: "history".into(), tracks: tracks.to_vec(), index: i });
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
        self.go_menu_items(ui, t);
        self.like_menu_item(ui, t, "");
        if menu_item(ui, ic::CLOSE, "Remove from history").clicked() {
            self.history.retain(|p| p.at != at);
            self.be.send(Cmd::ForgetPlay(at));
            ui.close();
        }
    }
}

/// Drag-to-reorder for a list of rows laid out top to bottom. `started` is the row whose drag
/// began this frame. While dragging, a line shows where the row will land; when it is dropped,
/// returns (from, to) as queue positions.
pub(crate) fn reorder(ui: &mut Ui, rows: &[Rect], started: Option<usize>, salt: &str) -> Option<(usize, usize)> {
    let key = Id::unique(("reorder", salt));
    if let Some(i) = started {
        ui.data_mut(|d| d.insert_temp(key, i));
    }
    let from = ui.data(|d| d.get_temp::<usize>(key))?;
    if from >= rows.len() {
        ui.data_mut(|d| d.remove::<usize>(key));
        return None;
    }
    let pointer = ui.input(|i| i.pointer.latest_pos());
    let down = ui.input(|i| i.pointer.primary_down());
    // Where it would go: before the first row whose middle is below the pointer.
    let slot = pointer.map(|p| rows.iter().take_while(|r| r.center().y < p.y).count()).unwrap_or(from);
    let to = if slot > from { slot - 1 } else { slot };
    if !down {
        ui.data_mut(|d| d.remove::<usize>(key));
        return (to != from).then_some((from, to));
    }
    ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    if to != from {
        let y = if slot == 0 { rows[0].top() } else { rows[slot - 1].bottom() };
        let x = rows[0].x_range();
        ui.painter().hline(x.min + 6.0..=x.max - 6.0, y, Stroke::new(2.0, TEXT));
        ui.painter().circle_filled(pos2(x.min + 6.0, y), 4.0, TEXT);
    }
    ui.painter().rect_stroke(rows[from], R_CTRL, Stroke::new(1.0, tone().faint), egui::StrokeKind::Inside);
    // Scroll while dragging near the top or bottom edge.
    if let Some(p) = pointer {
        let clip = ui.clip_rect();
        let edge = 48.0;
        let dy = if p.y < clip.top() + edge {
            (clip.top() + edge - p.y) * 0.4
        } else if p.y > clip.bottom() - edge {
            -(p.y - (clip.bottom() - edge)) * 0.4
        } else {
            0.0
        };
        if dy != 0.0 {
            ui.scroll_with_delta(vec2(0.0, dy));
        }
    }
    ui.ctx().request_repaint();
    None
}

fn local_time(at: u64) -> Option<chrono::DateTime<chrono::Local>> {
    chrono::DateTime::from_timestamp(at as i64, 0).map(|d| d.with_timezone(&chrono::Local))
}

/// "Today", "Yesterday", a weekday within the last week, else the date.
fn day_label(d: chrono::NaiveDate, today: chrono::NaiveDate) -> String {
    use chrono::Datelike;
    let ago = (today - d).num_days();
    match ago {
        0 => "Today".into(),
        1 => "Yesterday".into(),
        2..=6 => d.format("%A").to_string(),
        _ if d.year() == today.year() => d.format("%-d %B").to_string(),
        _ => d.format("%-d %B %Y").to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    #[test]
    fn day_labels() {
        let today = NaiveDate::from_ymd_opt(2026, 12, 13).unwrap();
        let d = |m, dd| NaiveDate::from_ymd_opt(2026, m, dd).unwrap();
        assert_eq!(day_label(today, today), "Today");
        assert_eq!(day_label(d(12, 12), today), "Yesterday");
        assert_eq!(day_label(d(12, 9), today), "Wednesday");
        assert_eq!(day_label(d(11, 2), today), "2 November");
        assert_eq!(day_label(NaiveDate::from_ymd_opt(2025, 1, 5).unwrap(), today), "5 January 2025");
    }
}
