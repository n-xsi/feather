//! Music files on this PC, played without Spotify: the folders to look in, and what's found there.

use crate::ui::{filter::Filter, open::open_folder, prelude::*};
use std::{path::PathBuf, sync::mpsc::TryRecvError};

/// Music found on this PC, and the state of looking for it.
#[derive(Default)]
pub struct LocalFiles {
    pub songs: Vec<Track>,
    pub loaded: bool,
    pub scanning: bool,
    /// It has been looked for since Feather started.
    pub asked: bool,
    filter: String,
    /// The answer from the open "Add folder" dialog.
    picking: Option<Receiver<Option<PathBuf>>>,
}

impl App {
    /// Take in what a scan found.
    pub fn set_local(&mut self, songs: Vec<Track>) {
        self.local.loaded = true;
        self.local.scanning = false;
        let list = Collection {
            key: "local".into(),
            title: "Local files".into(),
            total: songs.len() as u32,
            tracks: songs.clone(),
            complete: true,
            ..Default::default()
        };
        self.colls.insert(list.key.clone(), list);
        self.local.songs = songs;
    }

    /// Look for music once after starting, and whenever the user adds a folder.
    pub fn watch_local(&mut self) {
        if !self.local.asked {
            self.local.asked = true;
            self.scan_local();
        }
        self.poll_folder_pick();
    }

    /// Folders searched for local music.
    fn local_dirs(&self) -> Vec<String> {
        self.side.local_dirs.clone().unwrap_or_else(crate::local::default_dirs)
    }

    fn set_local_dirs(&mut self, dirs: Vec<String>) {
        self.side.local_dirs = Some(dirs);
        self.side.save();
        self.scan_local();
    }

    fn scan_local(&mut self) {
        self.local.scanning = true;
        self.be.send(Cmd::LocalScan(self.local_dirs()));
    }

    /// Starts the folder picker on its own thread (the dialog is modal).
    fn pick_folder(&mut self) {
        if self.local.picking.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(rfd::FileDialog::new().set_title("Add a music folder").pick_folder());
        });
        self.local.picking = Some(rx);
    }

    fn poll_folder_pick(&mut self) {
        let Some(rx) = &self.local.picking else { return };
        let picked = match rx.try_recv() {
            Ok(dir) => dir,
            Err(TryRecvError::Disconnected) => None,
            Err(TryRecvError::Empty) => return,
        };
        self.local.picking = None;
        let Some(dir) = picked.map(|d| d.display().to_string()) else { return };
        let mut dirs = self.local_dirs();
        if !dirs.iter().any(|d| d.eq_ignore_ascii_case(&dir)) {
            dirs.push(dir);
            self.set_local_dirs(dirs);
        }
    }

    pub fn page_local(&mut self, ui: &mut Ui) {
        page_title(ui, "Local files");
        // (Put back once they're drawn.)
        let songs = std::mem::take(&mut self.local.songs);
        self.local_tools(ui, &songs);
        ui.add_space(20.0);
        self.folder_rows(ui);
        ui.add_space(24.0);
        self.local_songs(ui, &songs);
        self.local.songs = songs;
    }

    /// Play them, add a folder, or look again.
    fn local_tools(&mut self, ui: &mut Ui, songs: &[Track]) {
        let (at, w) = (ui.cursor().min, ui.available_width());
        let none = songs.is_empty();
        let x = if none { at.x } else { self.play_buttons(ui, at, "local", songs) + 14.0 };
        let (picking, scanning) = (self.local.picking.is_some(), self.local.scanning);
        let add = if picking { "Choose a folder" } else { "Add folder" };
        let scan = if scanning { "Scanning" } else { "Scan again" };
        // In a row of their own where there's no room beside Play.
        let need = button_w(ui, Lead::Nothing, add) + 8.0 + button_w(ui, Lead::Nothing, scan);
        let first = if x + need > at.x + w { at + vec2(0.0, 54.0) } else { pos2(x, at.y) };
        let tools = Rect::from_min_max(first, pos2(at.x + w, first.y + 44.0));
        let row = egui::UiBuilder::new().max_rect(tools).layout(egui::Layout::left_to_right(egui::Align::Center));
        ui.scope_builder(row, |ui| {
            let look = if none { Look::Main } else { Look::Soft };
            if btn(ui, add, look, !picking).clicked() {
                self.pick_folder();
            }
            if btn(ui, scan, Look::Soft, !scanning).clicked() {
                self.scan_local();
            }
        });
        if picking {
            ui.ctx().request_repaint_after(Duration::from_millis(200));
        }
        ui.advance_cursor_after_rect(Rect::from_min_max(at, tools.max));
    }

    /// The folders looked in. Each opens in the file manager; its cross stops looking there.
    fn folder_rows(&mut self, ui: &mut Ui) {
        let mut dirs = self.local_dirs();
        let mut remove = None;
        ui.spacing_mut().item_spacing.y = 0.0;
        for (i, d) in dirs.iter().enumerate() {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(640.0), 38.0), Sense::hover());
            let id = Id::unique(("dir", d));
            let resp = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            describe(&resp, d);
            let over = pointed_at(ui, r);
            hover_fill(ui, r, id, over, R_CTRL, tone().hover);
            let cy = r.center().y;
            ui.painter().text(pos2(r.left() + 20.0, cy), Align2::CENTER_CENTER, ic::FOLDER, icon(15.0), tone().dim);
            let g = line_galley(ui, d, body(14.0), TEXT, r.width() - 90.0);
            ui.painter().galley(pos2(r.left() + 42.0, cy - g.size().y / 2.0), g, TEXT);
            let c = pos2(r.right() - 20.0, cy);
            let tip = "Stop looking in this folder. Its files stay where they are.";
            if over && icon_btn(ui, c, 28.0, (ic::CLOSE, 9.5), false, tip, id.with("x")).clicked() {
                remove = Some(i);
            } else if resp.on_hover_text("Open this folder").clicked() {
                open_folder(Path::new(d));
            }
        }
        if let Some(i) = remove {
            dirs.remove(i);
            self.set_local_dirs(dirs);
        }
    }

    fn local_songs(&mut self, ui: &mut Ui, songs: &[Track]) {
        if songs.is_empty() {
            if self.local.loaded {
                empty(ui, "No music found yet", "Add a folder with MP3, FLAC, M4A, OGG or WAV files.");
            } else {
                bone_rows(ui, 5);
            }
            return;
        }
        let length = model::fmt_total(songs.iter().map(|t| t.duration_ms).sum());
        let all = format!("{}, {length}", plural(songs.len(), "song"));
        let w = (ui.available_width() - text_width(ui, &all, body(14.0)) - 24.0).clamp(120.0, 260.0);
        ui.horizontal(|ui| {
            search_field(ui, &mut self.local.filter, "local", "Filter", w, 36.0, false);
            ui.add_space(14.0);
            quiet(ui, &all);
        });
        ui.add_space(14.0);
        let filter = Filter::of(&self.local.filter);
        let opts = ListOpts { album: true, art: true, ..Default::default() };
        if filter.is_empty() {
            self.track_list(ui, "local", songs, opts);
            return;
        }
        let fits = |t: &&Track| filter.takes([t.name.as_str(), &t.artist_line(), t.album_name()]);
        let found: Vec<Track> = songs.iter().filter(fits).cloned().collect();
        if found.is_empty() {
            return empty(ui, "Nothing matches", "");
        }
        self.track_list(ui, "local", &found, opts);
    }
}
