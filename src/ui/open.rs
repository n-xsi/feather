//! Opening what isn't in Feather: web pages, and folders on this PC.

use crate::ui::prelude::*;
use std::process::Command;

/// Open a web page in the browser.
pub fn open_link(ui: &Ui, url: impl ToString) {
    ui.ctx().open_url(egui::OpenUrl::new_tab(url));
}

/// Open the file manager at a folder.
pub fn open_folder(dir: &Path) {
    let program = if cfg!(windows) {
        "explorer"
    } else if cfg!(target_os = "macos") {
        "open"
    } else {
        "xdg-open"
    };
    if let Ok(mut child) = Command::new(program).arg(dir).spawn() {
        // Collect it when it ends, or Linux keeps a dead entry for it as long as Feather runs.
        std::thread::spawn(move || child.wait());
    }
}

/// Open the file manager at a file (selected, on Windows and macOS).
pub fn show_in_folder(file: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let _ = Command::new("explorer").raw_arg(format!("/select,\"{}\"", file.display())).spawn();
    }
    #[cfg(target_os = "macos")]
    if let Ok(mut child) = Command::new("open").arg("-R").arg(file).spawn() {
        std::thread::spawn(move || child.wait());
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    if let Some(dir) = file.parent() {
        open_folder(dir);
    }
}
