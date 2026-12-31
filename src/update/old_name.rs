//! Copies installed before 0.6.0, when the app was called Resona. An update leaves their folder and
//! program file as they are, so pinned shortcuts still work, and this gives them the new name where
//! people read it.

use super::{install::list_app, program::exe};
use std::{
    fs,
    path::{Path, PathBuf},
    ptr::null,
};
use windows_sys::Win32::UI::Shell::{SHCNE_ASSOCCHANGED, SHCNF_IDLIST, SHChangeNotify};

/// Rename this copy's shortcuts and its entry in Windows' list of apps, if it's one of those.
pub fn replace() {
    if !exe().is_ok_and(|exe| installed_as_resona(&exe)) {
        return;
    }
    list_app("DisplayName", "Feather");
    let start_menu = dirs::config_dir().map(|d| d.join(r"Microsoft\Windows\Start Menu\Programs"));
    if rename_shortcuts([start_menu, dirs::desktop_dir()]) {
        // Windows remembers icons, and would go on showing the old one.
        // Safety: this message carries no data.
        unsafe { SHChangeNotify(SHCNE_ASSOCCHANGED as i32, SHCNF_IDLIST, null(), null()) };
    }
}

/// Whether the installer put it there: a copy that was only unzipped has no shortcuts of its own.
fn installed_as_resona(exe: &Path) -> bool {
    exe.ends_with("resona.exe") && exe.with_file_name("unins000.exe").is_file()
}

/// Returns whether there was one to rename.
fn rename_shortcuts(folders: [Option<PathBuf>; 2]) -> bool {
    let mut any = false;
    for folder in folders.into_iter().flatten() {
        any |= fs::rename(folder.join("Resona.lnk"), folder.join("Feather.lnk")).is_ok();
    }
    any
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_old_install_gets_the_new_name() {
        let dir = std::env::temp_dir().join(format!("feather-old-name-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        assert!(!installed_as_resona(&dir.join("resona.exe")), "only unzipped");
        fs::write(dir.join("unins000.exe"), "").unwrap();
        assert!(installed_as_resona(&dir.join("resona.exe")));
        assert!(!installed_as_resona(&dir.join("feather.exe")), "installed under the new name");

        fs::write(dir.join("Resona.lnk"), "shortcut").unwrap();
        assert!(rename_shortcuts([None, Some(dir.clone())]));
        assert!(!rename_shortcuts([None, Some(dir.clone())]), "done already");
        assert_eq!(fs::read(dir.join("Feather.lnk")).unwrap(), b"shortcut");
        assert!(!dir.join("Resona.lnk").exists());
        let _ = fs::remove_dir_all(&dir);
    }
}
