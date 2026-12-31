//! Settings, Storage: what's kept on this PC.

use super::parts::{section, setting_row};
use crate::ui::prelude::*;

impl App {
    pub(super) fn storage_settings(&mut self, ui: &mut Ui, s: &mut Settings) {
        let sizes = self.settings_page.cache_sizes.map_or_else(
            || "Measuring".to_owned(),
            |c| {
                let (audio, images, data) = (fmt_bytes(c.audio), fmt_bytes(c.images), fmt_bytes(c.data));
                format!("{audio} of songs, {images} of covers and {data} of library data")
            },
        );
        section(ui, "", |ui| {
            setting_row(ui, concat!("Kept on this ", computer!()), &sizes, |ui| {
                if btn(ui, "Clear", Look::Soft, true).clicked() {
                    self.be.send(Cmd::ClearCache);
                }
            });
            let desc = "Songs you've played start at once the next time, and use no data.";
            setting_row(ui, "Most space for songs", desc, |ui| {
                choice(
                    ui,
                    &mut s.audio_cache_gb,
                    &[(1, "1 GB"), (2, "2 GB"), (5, "5 GB"), (10, "10 GB"), (20, "20 GB")],
                );
            });
        });
    }
}

fn fmt_bytes(b: u64) -> String {
    let mb = b as f64 / (1024.0 * 1024.0);
    if mb >= 1024.0 {
        format!("{:.1} GB", mb / 1024.0)
    } else if mb >= 1.0 {
        format!("{mb:.0} MB")
    } else {
        format!("{} KB", b / 1024)
    }
}
