//! The history page: songs played on this PC, day by day.

use crate::{
    history::Played,
    ui::{
        filter::Filter,
        prelude::*,
        rows::{RowLook, album_of},
    },
};
use chrono::{DateTime, Datelike, Local, NaiveDate};

/// The listening history, newest first.
#[derive(Default)]
pub struct History {
    pub plays: Vec<Played>,
    /// The page was opened, so the list was asked for and is kept up to date.
    pub asked: bool,
    filter: String,
}

impl App {
    pub fn page_history(&mut self, ui: &mut Ui) {
        if !self.history.asked {
            self.history.asked = true;
            self.be.send(Cmd::History);
        }
        ui.spacing_mut().item_spacing.y = 0.0;
        page_title(ui, "Recently played");
        if self.history.plays.is_empty() {
            let how =
                concat!("Songs show up here after 30 seconds of playing. The list stays on this ", computer!(), ".");
            return empty(ui, "No songs yet", how);
        }

        // (Put back once they're drawn.)
        let mut plays = std::mem::take(&mut self.history.plays);
        let filter = Filter::of(&self.history.filter);
        let shown: Vec<&Played> = plays.iter().filter(|p| takes(&filter, &p.track)).collect();
        let clear = self.history_tools(ui, &shown);
        ui.add_space(22.0);
        if shown.is_empty() {
            empty(ui, "Nothing matches", "");
        }
        let forget = self.history_days(ui, &shown);
        if clear {
            plays.clear();
            self.be.send(Cmd::ClearHistory);
        } else if let Some(at) = forget {
            plays.retain(|p| p.at != at);
            self.be.send(Cmd::ForgetPlay(at));
        }
        self.history.plays = plays;
    }

    /// Play what's shown, and filter or clear the list. Returns whether to clear it.
    fn history_tools(&mut self, ui: &mut Ui, shown: &[&Played]) -> bool {
        let mut clear = false;
        ui.horizontal(|ui| {
            ui.set_min_height(36.0);
            if btn(ui, "Play all", Look::Soft, !shown.is_empty()).clicked() {
                self.acts.push(Act::play("history", &songs_of(shown), 0));
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                clear = clear_button(ui);
                let w = ui.available_width().min(240.0);
                search_field(ui, &mut self.history.filter, "history", "Filter", w, 36.0, false);
            });
        });
        clear
    }

    /// The plays, with a heading for each day. Returns when the one was that's to be forgotten.
    fn history_days(&mut self, ui: &mut Ui, shown: &[&Played]) -> Option<u64> {
        let today = Local::now().date_naive();
        let (mut day, mut forget) = (None, None);
        for (i, p) in shown.iter().enumerate() {
            let when = local_time(p.at);
            let its_day = when.map(|w| w.date_naive());
            if its_day != day || i == 0 {
                day = its_day;
                if i > 0 {
                    ui.add_space(26.0);
                }
                section_head(ui, &day.map(|d| day_label(d, today)).unwrap_or_default(), None);
            }
            let time = when.map(|w| w.format("%H:%M").to_string()).unwrap_or_default();
            if self.history_line(ui, shown, i, time) {
                forget = Some(p.at);
            }
        }
        forget
    }

    /// Play `i`, which was at `time`. Returns whether it's to be forgotten.
    fn history_line(&mut self, ui: &mut Ui, shown: &[&Played], i: usize, time: String) -> bool {
        let Played { track: t, at, context } = shown[i];
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::hover());
        if !ui.is_rect_visible(rect) {
            return false;
        }
        let resp = ui.interact(rect, Id::unique(("history-line", at, i)), Sense::click());
        // Where it was played from, or its album.
        let from = context.as_deref().map(|key| (self.context_title(key), Route::from_key(key)));
        let from = from.filter(|(title, _)| !title.is_empty());
        let now = self.on_now(t);
        let look = RowLook {
            lead: time,
            art: true,
            side: from.or_else(|| album_of(t)),
            liked: self.liked(t, ""),
            now,
            lit: pointed_at(ui, rect) || menu_open(ui, &resp),
            ..Default::default()
        };
        let hits = self.song_row(ui, rect, resp.id, t, look);
        if hits.play || resp.double_clicked() {
            self.play_or_pause(now.is_some() && hits.play, Act::play("history", &songs_of(shown), i));
        }
        let mut forget = false;
        row_menu(&resp, &hits.more, |ui| {
            self.play_items(ui, "history", &songs_of(shown), i);
            self.go_items(ui, t);
            self.like_item(ui, t, "");
            forget |= menu_pick(ui, ic::CLOSE, "Remove from history");
        });
        forget
    }
}

fn songs_of(plays: &[&Played]) -> Vec<Track> {
    plays.iter().map(|p| p.track.clone()).collect()
}

fn takes(filter: &Filter, t: &Track) -> bool {
    let artists = t.artists.iter().map(|a| a.name.as_str());
    filter.takes([t.name.as_str(), t.album_name()].into_iter().chain(artists))
}

/// Clearing the history takes a second click within a few seconds. Returns whether that came.
fn clear_button(ui: &mut Ui) -> bool {
    let id = Id::unique("history-clear-armed");
    let now = ui.input(|i| i.time);
    let armed = ui.data(|d| d.get_temp::<f64>(id)).is_some_and(|t| now - t < 4.0);
    let label = if armed { "Click again to clear" } else { "Clear history" };
    let clicked = btn(ui, label, Look::Soft, true).clicked();
    if clicked {
        ui.data_mut(|d| d.insert_temp(id, if armed { f64::NEG_INFINITY } else { now }));
    }
    if armed {
        ui.ctx().request_repaint_after(Duration::from_millis(500));
    }
    armed && clicked
}

fn local_time(at: u64) -> Option<DateTime<Local>> {
    DateTime::from_timestamp(at as i64, 0).map(|d| d.with_timezone(&Local))
}

/// "Today", "Yesterday", a weekday within the last week, else the date.
fn day_label(d: NaiveDate, today: NaiveDate) -> String {
    match (today - d).num_days() {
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
