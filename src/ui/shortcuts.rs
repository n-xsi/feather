//! Keyboard shortcuts at work: what the pressed keys do.

use crate::ui::{keybinds::Action, prelude::*, stage::Beside};

impl App {
    pub fn shortcuts(&mut self, ctx: &egui::Context) {
        if self.welcome.open {
            return;
        }
        // While a shortcut is being recorded in Settings, keys go there instead.
        if self.settings_page.recording.is_some() {
            if self.nav.route != Route::Settings {
                self.settings_page.recording = None;
            }
            return;
        }
        let typing = ctx.memory(|m| m.focused().is_some());
        let (actions, mouse_back, mouse_fwd, esc) = ctx.input(|i| {
            (
                self.keybinds.pressed(i, typing),
                i.pointer.button_pressed(egui::PointerButton::Extra1),
                i.pointer.button_pressed(egui::PointerButton::Extra2),
                i.key_pressed(Key::Escape),
            )
        });
        if mouse_back {
            self.acts.push(Act::Back);
        }
        if mouse_fwd {
            self.acts.push(Act::Forward);
        }
        // (Escape closes an open menu first.)
        if self.stage.open && esc && !egui::Popup::is_any_open(ctx) {
            self.acts.push(Act::Stage(false));
        }
        let roomy = self.stage_has_room(ctx.content_rect());
        for a in actions {
            match a {
                Action::Lyrics if roomy => self.show_beside(Beside::Lyrics),
                Action::ToggleQueue if roomy => self.show_beside(Beside::Queue),
                a => self.run_action(a),
            }
        }
    }

    fn run_action(&mut self, a: Action) {
        match a {
            Action::PlayPause => self.cmd(Cmd::TogglePause),
            Action::Next => self.cmd(Cmd::Next),
            Action::Previous => self.cmd(Cmd::Prev),
            Action::SeekForward => self.seek_by(10_000),
            Action::SeekBack => self.seek_by(-10_000),
            Action::VolumeUp => self.cmd(Cmd::Volume((self.pb.volume + 0.05).min(1.0))),
            Action::VolumeDown => self.cmd(Cmd::Volume((self.pb.volume - 0.05).max(0.0))),
            Action::Mute => self.toggle_mute(),
            Action::Shuffle => self.cmd(Cmd::Shuffle(!self.pb.shuffle)),
            Action::Repeat => self.cmd(Cmd::Repeat(self.pb.repeat.next())),
            Action::Like => {
                let Some(t) = self.pb.track.clone() else { return };
                if let Some(on) = self.liked(&t, "") {
                    self.like(&t.id, !on);
                }
            }
            Action::Search => {
                self.search.focus = true;
                self.open(Route::Search);
            }
            Action::Back => self.acts.push(Act::Back),
            Action::Forward => self.acts.push(Act::Forward),
            Action::ToggleSidebar => self.set_collapsed(!self.side.collapsed),
            Action::ToggleQueue => self.toggle_next(),
            Action::Lyrics if self.nav.route == Route::Lyrics => self.acts.push(Act::Back),
            Action::Lyrics => self.open(Route::Lyrics),
            Action::NowPlaying => self.acts.push(Act::Stage(!self.stage.open)),
            Action::Fullscreen => self.acts.push(Act::Fullscreen(!self.stage.fullscreen)),
            Action::Settings => self.open(Route::Settings),
            Action::Queue => self.open(Route::Queue),
            Action::History => self.open(Route::History),
        }
    }

    /// Skip this many milliseconds forward, or back.
    fn seek_by(&mut self, by: i64) {
        let Some(dur) = self.pb.track.as_ref().map(|t| t.duration_ms) else { return };
        let to = self.pb.position_now().saturating_add_signed(by);
        // Never quite to the end, which would skip the song.
        self.seek_to(if by > 0 { to.min(dur.saturating_sub(500)) } else { to });
    }
}
