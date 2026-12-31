//! What people see the first time this version runs: what changed, what's new, and a look to pick
//! right away. Settings, About shows it again.

use super::{PAD, note, panel, title_line};
use crate::{
    ui::{
        appearance::{PRESETS, Pick},
        keybinds::Action,
        open::open_link,
        prelude::*,
        settings::{LABEL_H, music_card, new_card, segments, theme_card},
        window::{POINTER_ONLY, drag_zone, window_buttons},
    },
    update::CHANGES_URL,
};

/// The version this is about. It's saved once it has been read, so that it shows only once.
const NEWS: &str = "0.6.0";

#[derive(Default)]
pub struct Welcome {
    pub open: bool,
    /// They had the app when it was called Resona.
    pub back: bool,
}

/// What it says.
struct Words {
    title: &'static str,
    intro: &'static str,
    head: &'static str,
    points: [Point; 4],
}

struct Point {
    title: &'static str,
    text: &'static str,
    /// Something it's about that has a shortcut.
    key: Option<Action>,
}

impl Point {
    const fn new(title: &'static str, text: &'static str) -> Self {
        Point { title, text, key: None }
    }
}

const COLOURS: Point = Point::new(
    "Colours from your music",
    "The window takes its colours from the cover that's playing. Or pick a theme and keep it.",
);

/// For people who had Resona.
const BACK: Words = Words {
    title: "Resona is now Feather",
    intro: "The name, the logo and the layout changed. Your settings, sign-in and playlists didn't.",
    head: "What's new",
    points: [
        Point::new("A new layout", "The player moved to the bottom, and what plays next has the right side to itself."),
        COLOURS,
        Point {
            key: Some(Action::NowPlaying),
            ..Point::new(
                "The queue in full screen",
                "See what plays next beside the cover. The lyrics are still one click away.",
            )
        },
        Point::new(
            "A heart on every song",
            "Like songs right where they're listed: in playlists, albums, search and your history.",
        ),
    ],
};

/// For everyone else.
const NEW: Words = Words {
    title: "Welcome to Feather",
    intro: "A light app for your Spotify library, its lyrics and your own music files.",
    head: "Good to know",
    points: [
        Point::new(
            "Where things are",
            "Your library is on the left, what plays next on the right, and the player along the bottom.",
        ),
        COLOURS,
        Point {
            key: Some(Action::NowPlaying),
            ..Point::new(
                "Lyrics in full screen",
                "They fill in as they're sung, and the queue can take their place when you want it.",
            )
        },
        Point::new(
            "Your own files too",
            "Add folders of music under Local files. They play in the same queue as Spotify.",
        ),
    ],
};

/// The two sides, and the space between them.
const WORDS_W: f32 = 352.0;
const LOOKS_W: f32 = 344.0;
const GUTTER: f32 = 48.0;
/// The row with the button, under what scrolls.
const FOOT: f32 = 72.0;
const BUTTON_H: f32 = 44.0;

impl App {
    /// Open it, unless it has been read.
    pub fn greet(&mut self) {
        self.welcome.open |= unread(&self.settings);
    }

    fn close_welcome(&mut self) {
        self.welcome.open = false;
        if unread(&self.settings) {
            self.settings.news_read = NEWS.into();
            self.be.send(Cmd::ApplySettings(self.settings.clone()));
        }
    }

    /// The prompt over the rest of the window, along with the window's own buttons, which end at
    /// `right`. Returns whether it's there.
    pub fn welcome(&mut self, ctx: &egui::Context, right: Pos2) -> bool {
        let open = self.welcome.open;
        let shown = smooth(ctx.animate_bool_with_time(Id::unique("welcome-shown"), open, 0.16));
        if shown == 0.0 && !open {
            return false;
        }
        let full = ctx.content_rect();
        let area = egui::Area::new(Id::unique("welcome"))
            .order(egui::Order::Foreground)
            .fixed_pos(full.min)
            .constrain(false)
            .interactable(open);
        if open {
            // Nothing below can be reached, by keyboard either.
            ctx.memory_mut(|m| m.set_modal_layer(area.layer()));
        }
        area.show(ctx, |ui| {
            ui.set_opacity(shown);
            ui.allocate_rect(full, POINTER_ONLY);
            ui.painter().rect_filled(full, 0, Color32::from_black_alpha(150));
            drag_zone(ui, Rect::from_min_size(full.min, vec2(full.width(), GAP + TOP_H)), "drag-welcome");
            // In a narrow window, the card is right under the window's buttons.
            let top = if full.width() < 1100.0 { GAP + TOP_H - 6.0 } else { 40.0 };
            let room = Rect::from_min_max(full.min + vec2(12.0, top), full.max - vec2(12.0, 40.0));
            let done = inside(ui, room, |ui| self.welcome_card(ui));
            ui.set_opacity(1.0);
            window_buttons(ui, right.x, right.y, tone().dim, tone().raised);
            if open {
                let enter = ui.memory(|m| m.focused().is_none()) && ui.input(|i| i.key_pressed(Key::Enter));
                if done || enter || ui.input(|i| i.key_pressed(Key::Escape)) {
                    self.close_welcome();
                }
            }
        });
        true
    }

    /// Returns whether its button was clicked.
    fn welcome_card(&mut self, ui: &mut Ui) -> bool {
        let room = ui.max_rect().width();
        let whole = WORDS_W + GUTTER + LOOKS_W + 2.0 * PAD.x;
        let wide = room >= whole;
        let w = if wide { whole } else { room.min(WORDS_W + 2.0 * PAD.x) };
        let words = if self.welcome.back { &BACK } else { &NEW };
        let card = panel(ui, w, "welcome", FOOT, |ui| {
            if !wide {
                self.say(ui, words);
                ui.add_space(34.0);
                self.looks(ui);
                return;
            }
            let o = ui.cursor().min;
            let side = |x: f32, w: f32| Rect::from_min_size(o + vec2(x, 0.0), vec2(w, f32::INFINITY));
            inside(ui, side(0.0, WORDS_W), |ui| self.say(ui, words));
            inside(ui, side(WORDS_W + GUTTER, LOOKS_W), |ui| self.looks(ui));
        });

        let label = if unread(&self.settings) { "Start listening" } else { "Done" };
        let at = pos2(card.left() + PAD.x, card.bottom() - PAD.y - BUTTON_H);
        let r = Rect::from_min_size(at, vec2(button_w(ui, Lead::Nothing, label) + 24.0, BUTTON_H));
        let done = button(ui, r, Lead::Nothing, label, Look::Main, Id::unique("welcome-done")).clicked();
        if self.welcome.back {
            let at = Rect::from_min_size(pos2(r.right() + 22.0, r.center().y - 8.0), vec2(120.0, 16.0));
            if inside(ui, at, |ui| link(ui, "All changes").clicked()) {
                open_link(ui, CHANGES_URL);
            }
        }
        if wide {
            let at = pos2(at.x + WORDS_W + GUTTER, r.center().y);
            let hint = "You can change it any time in Settings.";
            ui.painter().text(at, Align2::LEFT_CENTER, hint, body(13.5), tone().dim);
        }
        done
    }

    fn say(&self, ui: &mut Ui, words: &Words) {
        let h = mark_height(6.0);
        let (r, _) = ui.allocate_exact_size(vec2(4.0 * h, h), Sense::hover());
        logo(ui.painter(), r.left_center() + vec2(h * 0.4, 0.0), 6.0);
        ui.add_space(24.0);
        title_line(ui, words.title);
        note(ui, words.intro);
        ui.add_space(26.0);
        ui.label(egui::RichText::new(words.head).font(heavy(17.0)));
        let w = ui.available_width();
        for p in &words.points {
            ui.add_space(10.0);
            ui.horizontal(|ui| {
                ui.label(line_galley(ui, p.title, semi(14.5), TEXT, w - 80.0));
                if let Some(key) = p.key.and_then(|a| self.keybinds.get(a)) {
                    key_cap(ui, &key.text());
                }
            });
            ui.add_space(-4.0);
            ui.label(wrap_galley(ui, p.text, body(13.5), tone().dim, w, 4));
        }
    }

    /// What the window can look like. It changes as soon as something is picked.
    fn looks(&mut self, ui: &mut Ui) {
        const GAP: f32 = 16.0;
        let before = self.look.clone();
        let w = ui.available_width();
        ui.horizontal(|ui| {
            ui.set_min_height(36.0);
            ui.label(egui::RichText::new("Pick a look").font(heavy(17.0)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                segments(ui, &mut self.look.glass, &[(false, "Solid"), (true, "Frosted glass")], "welcome-style");
            });
        });
        ui.add_space(12.0);

        let window = ((w - GAP) / 2.0).floor();
        let size = vec2(window, (window * 0.6).round() + LABEL_H);
        let (area, _) = ui.allocate_exact_size(vec2(w, 3.0 * (size.y + GAP) - GAP), Sense::hover());
        let place = |i: usize| {
            let at = vec2((i % 2) as f32 * (size.x + GAP), (i / 2) as f32 * (size.y + GAP));
            Rect::from_min_size(area.min + at, size)
        };
        if music_card(ui, place(0), "Follows the music", self.look.changing) {
            self.look.changing = true;
        }
        for (i, (name, colors)) in PRESETS.into_iter().enumerate() {
            let pick = Pick::Preset(name.into());
            let on = !self.look.changing && self.look.picked == pick;
            if theme_card(ui, place(i + 1), &format!("welcome {name}"), name, on, colors) {
                self.look.pick(pick);
            }
        }
        if new_card(ui, place(PRESETS.len() + 1), "Make your own") {
            self.close_welcome();
            self.new_theme(ui.ctx());
        }
        if self.look != before {
            self.look.save();
        }
    }
}

fn unread(s: &Settings) -> bool {
    s.news_read != NEWS
}

/// Keys to press, after what they're for.
fn key_cap(ui: &mut Ui, keys: &str) {
    let g = ui.painter().layout_no_wrap(keys.to_owned(), semi(11.5), tone().dim);
    let (r, _) = ui.allocate_exact_size(g.size() + vec2(12.0, 5.0), Sense::hover());
    ui.painter().rect_filled(r, 5, tone().raised);
    ui.painter().galley(r.center() - g.size() / 2.0, g, tone().dim);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_shows_once() {
        let mut s: Settings = serde_json::from_str(r#"{"client_id": "x", "volume": 0.4}"#).unwrap();
        assert!(unread(&s), "settings from an older version");
        assert!(unread(&Settings::default()), "a new install");
        s.news_read = NEWS.into();
        let saved: Settings = serde_json::from_str(&serde_json::to_string(&s).unwrap()).unwrap();
        assert!(!unread(&saved));
        assert_eq!((saved.client_id.as_str(), saved.volume), ("x", 0.4));
    }
}
