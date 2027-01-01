//! The card at the bottom of the sidebar, when another device has the music or something needs to
//! be set up.

use crate::ui::{device::paint_device, prelude::*, settings::SettingsTab};

struct Notice {
    title: String,
    line: String,
    /// Kind of the other device
    device: Option<String>,
    act: Option<(&'static str, Act)>,
}

impl App {
    fn notice(&self) -> Option<Notice> {
        if let Some(name) = self.other_device() {
            return Some(Notice {
                title: name,
                line: if self.pb.playing { "Playing there now" } else { "Paused there" }.into(),
                device: Some(self.pb.remote.as_ref().map_or_else(String::new, |d| d.kind.clone())),
                act: Some((concat!("Play on this ", computer!()), Act::Cmd(Cmd::PlayHere))),
            });
        }
        let (title, line) = match &self.engine.state {
            EngineState::NeedKey => ("Add your Soloist key", "Spotify's player needs it to play music."),
            EngineState::Unpaired => {
                ("Pick \"Feather\" in Spotify", "Open Spotify on your phone or computer and tap the devices icon.")
            }
            EngineState::Offline => ("No connection to Spotify", "The player keeps trying."),
            EngineState::Failed(e) => ("The player stopped", e.as_str()),
            EngineState::Downloading => ("Getting the player", "Downloading it from Spotify."),
            _ => return None,
        };
        // a download doesn't need anything
        let act =
            (self.engine.state != EngineState::Downloading).then_some(("Open settings", Act::Go(Route::Settings)));
        Some(Notice { title: title.into(), line: line.into(), device: None, act })
    }

    fn heed(&mut self, act: Act) {
        if matches!(act, Act::Go(Route::Settings)) {
            self.settings_page.tab = SettingsTab::Playback;
        }
        self.acts.push(act);
    }

    /// Returns its height.
    pub(super) fn side_notice(&mut self, ui: &mut Ui, rect: Rect) -> f32 {
        let Some(n) = self.notice() else { return 0.0 };
        let w = rect.width() - 22.0;
        let x = if n.device.is_some() { 40.0 } else { 14.0 };
        let title = wrap_galley(ui, &n.title, semi(13.5), TEXT, w - x - 12.0, 2);
        let line = wrap_galley(ui, &n.line, body(12.5), tone().dim, w - x - 12.0, 4);
        let text_h = title.size().y + 2.0 + line.size().y;
        let h = 12.0 + text_h + if n.act.is_some() { 12.0 + 34.0 + 12.0 } else { 14.0 };
        let r = Rect::from_min_size(pos2(rect.left() + 12.0, rect.bottom() - h), vec2(w, h));
        ui.painter().rect_filled(r, R_CARD, tone().card);
        if let Some(kind) = &n.device {
            paint_device(ui.painter(), pos2(r.left() + 22.0, r.top() + 12.0 + text_h / 2.0), 17.0, kind, tone().live);
        }
        let at = r.min + vec2(x, 12.0);
        let y = title.size().y + 2.0;
        ui.painter().galley(at, title, TEXT);
        ui.painter().galley(at + vec2(0.0, y), line, TEXT);
        if let Some((label, act)) = n.act {
            let b = Rect::from_min_max(pos2(r.left() + 12.0, r.bottom() - 46.0), r.max - vec2(12.0, 12.0));
            if button(ui, b, Lead::Nothing, label, Look::Soft, Id::unique("side-notice")).clicked() {
                self.heed(act);
            }
        }
        h + 8.0
    }

    /// For the rail, just a button. Returns its height.
    pub(super) fn rail_notice(&mut self, ui: &mut Ui, rect: Rect) -> f32 {
        let Some(n) = self.notice() else { return 0.0 };
        let c = pos2(rect.center().x, rect.bottom() - 24.0);
        let tip = match &n.act {
            Some((label, _)) => format!("{}\n{}\n{label}", n.title, n.line),
            None => format!("{}\n{}", n.title, n.line),
        };
        ui.painter().rect_filled(Rect::from_center_size(c, vec2(44.0, 44.0)), R_CARD, tone().card);
        let resp = icon_btn(ui, c, 40.0, ("", 15.0), true, &tip, Id::unique("rail-notice"));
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
