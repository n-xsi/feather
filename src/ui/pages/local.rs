//! Local files page: music folders on this PC, scanned and played without Spotify.

use crate::ui::*;

impl App {
    pub(crate) fn set_local(&mut self, tracks: Vec<Track>) {
        self.local_loaded = true;
        self.local_scanning = false;
        self.colls.insert(
            "local".into(),
            Collection {
                key: "local".into(),
                title: "Local files".into(),
                total: tracks.len() as u32,
                tracks: tracks.clone(),
                complete: true,
                ..Default::default()
            },
        );
        self.local = tracks;
    }

    /// Folders searched for local music.
    pub(crate) fn local_dirs(&self) -> Vec<String> {
        self.side.local_dirs.clone().unwrap_or_else(crate::local::default_dirs)
    }

    pub(crate) fn scan_local(&mut self) {
        self.local_scanning = true;
        self.be.send(Cmd::LocalScan(self.local_dirs()));
    }

    /// Starts the folder picker on its own thread (the dialog is modal).
    pub(crate) fn pick_folder(&mut self) {
        if self.folder_pick.is_some() {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(rfd::FileDialog::new().set_title("Add a music folder").pick_folder());
        });
        self.folder_pick = Some(rx);
    }

    pub(crate) fn poll_folder_pick(&mut self) {
        let Some(rx) = &self.folder_pick else { return };
        match rx.try_recv() {
            Ok(Some(dir)) => {
                self.folder_pick = None;
                let d = dir.display().to_string();
                let mut dirs = self.local_dirs();
                if !dirs.iter().any(|x| x.eq_ignore_ascii_case(&d)) {
                    dirs.push(d);
                    self.side.local_dirs = Some(dirs);
                    self.side.save();
                    self.scan_local();
                }
            }
            Ok(None) | Err(std::sync::mpsc::TryRecvError::Disconnected) => self.folder_pick = None,
            Err(std::sync::mpsc::TryRecvError::Empty) => {}
        }
    }

    pub(crate) fn remove_folder(&mut self, d: &str) {
        let dirs: Vec<String> = self.local_dirs().into_iter().filter(|x| x != d).collect();
        self.side.local_dirs = Some(dirs);
        self.side.save();
        self.scan_local();
    }

    /// Music files on this PC: folders to look in, and everything found there.
    pub(crate) fn page_local(&mut self, ui: &mut Ui) {
        self.poll_folder_pick();
        let dirs = self.local_dirs();
        let tracks = self.local.clone();
        page_title(ui, "Local files");

        let at = ui.cursor().min;
        let w = ui.available_width();
        let none = tracks.is_empty();
        let x = if none { at.x } else { self.play_buttons(ui, at, "local", &tracks) + 14.0 };
        let picking = self.folder_pick.is_some();
        let tools = Rect::from_min_max(pos2(x, at.y), at + vec2(w, 44.0));
        let row = egui::UiBuilder::new().max_rect(tools).layout(egui::Layout::left_to_right(egui::Align::Center));
        ui.scope_builder(row, |ui| {
            let look = if none { Look::Main } else { Look::Soft };
            if btn(ui, if picking { "Choose a folder" } else { "Add folder" }, look, !picking).clicked() {
                self.pick_folder();
            }
            let label = if self.local_scanning { "Scanning" } else { "Scan again" };
            if btn(ui, label, Look::Soft, !self.local_scanning).clicked() {
                self.scan_local();
            }
        });
        if picking {
            ui.ctx().request_repaint_after(Duration::from_millis(200));
        }
        ui.advance_cursor_after_rect(Rect::from_min_size(at, vec2(w, 44.0)));
        ui.add_space(20.0);
        self.folder_rows(ui, &dirs);
        ui.add_space(24.0);

        if tracks.is_empty() {
            if self.local_loaded {
                empty(ui, "No music found yet", "Add a folder with MP3, FLAC, M4A, OGG or WAV files.");
            } else {
                bone_rows(ui, 5);
            }
            return;
        }
        let dur: u64 = tracks.iter().map(|t| t.duration_ms).sum();
        ui.horizontal(|ui| {
            search_field(ui, &mut self.local_q, "local", "Filter", w.min(260.0), 36.0, false);
            ui.add_space(14.0);
            let total = format!("{}, {}", plural(tracks.len(), "song"), model::fmt_total(dur));
            ui.label(egui::RichText::new(total).font(body(14.0)).color(tone().dim));
        });
        ui.add_space(14.0);
        let q = self.local_q.trim().to_lowercase();
        let shown: Vec<Track> = if q.is_empty() {
            tracks
        } else {
            tracks
                .into_iter()
                .filter(|t| {
                    t.name.to_lowercase().contains(&q)
                        || t.artist_line().to_lowercase().contains(&q)
                        || t.album.as_ref().is_some_and(|a| a.name.to_lowercase().contains(&q))
                })
                .collect()
        };
        if shown.is_empty() {
            return empty(ui, "Nothing matches", "");
        }
        self.track_list(ui, "local", &shown, ListOpts { album: true, art: true, ..Default::default() });
    }

    /// The folders looked in. Each opens in the file manager; its cross stops looking there.
    fn folder_rows(&mut self, ui: &mut Ui, dirs: &[String]) {
        let mut remove = None;
        ui.spacing_mut().item_spacing.y = 0.0;
        for d in dirs {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width().min(640.0), 38.0), Sense::hover());
            let id = Id::unique(("dir", d));
            let resp = ui.interact(r, id, Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
            describe(&resp, d);
            let hov = hover_ok(ui) && ui.rect_contains_pointer(r);
            hover_fill(ui, r, id, hov, R_CTRL, tone().hover);
            let cy = r.center().y;
            ui.painter().text(pos2(r.left() + 20.0, cy), Align2::CENTER_CENTER, ic::FOLDER, icon(15.0), tone().dim);
            let g = line_galley(ui, d, body(14.0), TEXT, r.width() - 90.0);
            ui.painter().galley(pos2(r.left() + 42.0, cy - g.size().y / 2.0), g, TEXT);
            let c = pos2(r.right() - 20.0, cy);
            let tip = "Stop looking in this folder. Its files stay where they are.";
            if hov && icon_btn(ui, c, 28.0, ic::CLOSE, 9.5, false, tip, id.with("x")).clicked() {
                remove = Some(d.clone());
            } else if resp.on_hover_text("Open this folder").clicked() {
                open_folder(Path::new(d));
            }
        }
        if let Some(d) = remove {
            self.remove_folder(&d);
        }
    }
}

/// Opens the file manager at a folder.
pub(crate) fn open_folder(dir: &std::path::Path) {
    let program = if cfg!(windows) { "explorer" } else { "xdg-open" };
    if let Ok(mut child) = std::process::Command::new(program).arg(dir).spawn() {
        // Collect it when it ends, or Linux keeps a dead entry for it as long as Resona runs.
        std::thread::spawn(move || child.wait());
    }
}

/// Opens the file manager at the file (selected, on Windows).
pub(crate) fn show_in_folder(p: &std::path::Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = std::process::Command::new("explorer").raw_arg(format!("/select,\"{}\"", p.display())).spawn();
    }
    #[cfg(not(windows))]
    if let Some(dir) = p.parent() {
        open_folder(dir);
    }
}
