//! The left sidebar: places to go, the library, what the player needs from the user, and the rail it
//! folds to.

mod items;
mod list;
mod notice;
mod places;
mod prefs;

pub use items::LibItem;
pub use prefs::{LibKind, LibShow, LibSort, SidePrefs};

use crate::ui::prelude::*;
use egui::scroll_area::ScrollBarVisibility;

/// What the user has saved on Spotify, and the state of the fields that filter it.
#[derive(Default)]
pub struct Library {
    pub playlists: Vec<Playlist>,
    /// Saved albums and followed artists.
    pub more: LibraryMore,
    pub loaded: bool,
    pub filter: String,
    /// The sidebar's filter field is open, and wants focus.
    pub filtering: bool,
    pub focus: bool,
    /// The library page's filter.
    pub page_filter: String,
}

impl App {
    /// Whether the sidebar is its rail: the user folded it, or the window is too narrow for it.
    pub fn folded(&self) -> bool {
        self.side.collapsed || self.fit != Fit::Full
    }

    pub fn set_collapsed(&mut self, on: bool) {
        self.side.collapsed = on;
        self.side.save();
    }

    pub fn sidebar(&mut self, ui: &mut Ui, rect: Rect) {
        self.remember_context();
        let folded = self.folded();
        self.side_head(ui, rect, folded);
        let notice_h = if folded { self.rail_notice(ui, rect) } else { self.side_notice(ui, rect) };

        let top = pos2(rect.left(), rect.top() + GAP + TOP_H - 4.0);
        let inner = Rect::from_min_max(top, pos2(rect.right(), rect.bottom() - notice_h));
        ui.scope_builder(egui::UiBuilder::new().max_rect(inner).id_salt("sidebar"), |ui| {
            ui.set_clip_rect(inner.intersect(ui.clip_rect()));
            ui.spacing_mut().item_spacing.y = 0.0;
            // The list scrolls on its own, or with everything else if that leaves it hardly any room.
            let apart = inner.height() - places::height(folded) >= 150.0;
            if apart {
                self.side_places(ui, folded);
                self.side_list_head(ui, folded);
            }
            let bar = if folded { ScrollBarVisibility::AlwaysHidden } else { ScrollBarVisibility::default() };
            let out = egui::ScrollArea::vertical()
                .id_salt(if apart { "side-list" } else { "side-all" })
                .auto_shrink([false, false])
                .scroll_bar_visibility(bar)
                .show(ui, |ui| {
                    if !apart {
                        self.side_places(ui, folded);
                        self.side_list_head(ui, folded);
                    }
                    self.side_list(ui, folded);
                });
            soft_edges(ui, &out);
        });
    }

    /// The mark, the name, and a button that folds all this to the rail.
    fn side_head(&mut self, ui: &mut Ui, rect: Rect, folded: bool) {
        let cy = rect.top() + GAP + TOP_H / 2.0;
        let hole = frame_at(ui.max_rect(), pos2(rect.left() + 30.0, cy));
        if folded {
            return mark(ui.painter(), pos2(rect.center().x, cy), 11.0, hole);
        }
        mark(ui.painter(), pos2(rect.left() + 31.0, cy), 11.0, hole);
        ui.painter().text(pos2(rect.left() + 52.0, cy - 0.5), Align2::LEFT_CENTER, "Resona", heavy(19.0), TEXT);
        let (c, id) = (pos2(rect.right() - 26.0, cy), Id::unique("side-fold"));
        if icon_btn(ui, c, 32.0, (ic::PANE_CLOSE, 13.0), false, "Fold the sidebar (Ctrl+B)", id).clicked() {
            self.set_collapsed(true);
        }
    }

    /// Remember what was played lately, for the "Last played" order.
    fn remember_context(&mut self) {
        let Some(key) = self.pb.context.clone() else { return };
        if self.side.recent.first() != Some(&key) {
            self.side.recent.retain(|k| *k != key);
            self.side.recent.insert(0, key);
            self.side.recent.truncate(200);
            self.side.save();
        }
    }
}
