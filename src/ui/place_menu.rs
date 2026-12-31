//! The menu of a playlist, album or artist, wherever it's shown.

use crate::ui::prelude::*;

impl App {
    /// What can be done with a place (by key).
    pub fn place_menu(&mut self, ui: &mut Ui, key: &str) {
        if menu_pick(ui, ic::PLAY, "Play") {
            self.acts.push(Act::PlayKey(key.to_owned()));
        }
        if menu_pick(ui, ic::SHUFFLE, "Shuffle play") {
            self.cmd(Cmd::Shuffle(true));
            self.acts.push(Act::PlayKey(key.to_owned()));
        }
        self.pin_item(ui, key);
        match key.split_once(':') {
            Some((kind, id)) => self.copy_item(ui, &format!("{kind}/{id}")),
            None => self.copy_item(ui, "collection/tracks"),
        }
    }

    /// Pin a place of the library to the sidebar, or unpin it. (Liked Songs is always there.)
    fn pin_item(&mut self, ui: &mut Ui, key: &str) {
        let pinned = self.side.pins.iter().any(|k| k == key);
        if key == "liked" || !(pinned || self.lib_items(64).iter().any(|it| it.key == key)) {
            return;
        }
        let (glyph, label) = if pinned { (ic::UNPIN, "Unpin") } else { (ic::PIN, "Pin to the sidebar") };
        if menu_pick(ui, glyph, label) {
            if pinned {
                self.side.pins.retain(|k| k != key);
            } else {
                self.side.pins.push(key.to_owned());
            }
            self.side.save();
        }
    }
}
