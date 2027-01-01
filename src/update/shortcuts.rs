//! Windows looks up an app's icon by what its shortcut says about the program: path, size and date.
//! After an update those are out of date, and if it has an old or blank icon for them, Task Manager
//! and the Start menu show that one. So our shortcuts are saved again.

use super::program::exe;
use std::{
    fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
};
use windows::{
    Win32::{
        Storage::FileSystem::WIN32_FIND_DATAW,
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
            IPersistFile, STGM_READWRITE,
        },
        UI::Shell::{IShellLinkW, SHCNE_UPDATEITEM, SHCNF_PATHW, SHChangeNotify, SLGP_RAWPATH, ShellLink},
    },
    core::{HSTRING, Interface, Result},
};

/// From before 0.6.0 and after. A pinned one keeps its name.
const NAMES: [&str; 2] = ["Feather.lnk", "Resona.lnk"];
const PINNED: &str = r"Microsoft\Internet Explorer\Quick Launch\User Pinned\TaskBar";

pub fn start_menu() -> Option<PathBuf> {
    dirs::config_dir().map(|d| d.join(r"Microsoft\Windows\Start Menu\Programs"))
}

/// Needs its own thread.
pub fn refresh() {
    let Ok(exe) = exe() else { return };
    let folders = [start_menu(), dirs::desktop_dir(), dirs::config_dir().map(|d| d.join(PINNED))];
    let all = folders.into_iter().flatten().flat_map(|dir| NAMES.map(|name| dir.join(name)));
    // SAFETY: closed again below, after everything that uses it
    if unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_err() {
        return;
    }
    for shortcut in all.filter(|p| p.is_file()) {
        match update(&shortcut, &exe) {
            Ok(true) => log::info!("refreshed {}", shortcut.display()),
            Ok(false) => {}
            Err(e) => log::warn!("{}: {e}", shortcut.display()),
        }
    }
    unsafe { CoUninitialize() };
}

/// Returns whether it was out of date. Leaves shortcuts to other programs alone.
fn update(shortcut: &Path, exe: &Path) -> Result<bool> {
    let file = HSTRING::from(shortcut);
    // SAFETY: COM is running on this thread, and the string and buffers outlive the calls
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
        let stored: IPersistFile = link.cast()?;
        stored.Load(&file, STGM_READWRITE)?;

        let (mut path, mut known) = ([0; 1024], WIN32_FIND_DATAW::default());
        link.GetPath(&mut path, &mut known, SLGP_RAWPATH.0 as u32)?;
        let path = String::from_utf16_lossy(path.split(|c| *c == 0).next().unwrap_or_default());
        if !same_file(Path::new(&path), exe) || is_current(&known, exe) {
            return Ok(false);
        }
        // the same path again changes nothing, so it needs another one first
        link.SetPath(&HSTRING::from(std::env::temp_dir().as_path()))?;
        link.SetPath(&HSTRING::from(path))?;
        stored.Save(&file, true)?;
        SHChangeNotify(SHCNE_UPDATEITEM, SHCNF_PATHW, Some(file.as_ptr().cast()), None);
    }
    Ok(true)
}

/// One of them can have short names in it, like `RUNNER~1`.
fn same_file(a: &Path, b: &Path) -> bool {
    a == b || fs::canonicalize(a).is_ok_and(|a| fs::canonicalize(b).is_ok_and(|b| a == b))
}

fn is_current(known: &WIN32_FIND_DATAW, exe: &Path) -> bool {
    let Ok(now) = fs::metadata(exe) else { return true };
    let written = known.ftLastWriteTime;
    let written = (written.dwHighDateTime as u64) << 32 | written.dwLowDateTime as u64;
    known.nFileSizeLow == now.file_size() as u32 && written == now.last_write_time()
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::core::PCWSTR;

    fn open(shortcut: &Path) -> IShellLinkW {
        unsafe {
            let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).unwrap();
            if shortcut.is_file() {
                link.cast::<IPersistFile>().unwrap().Load(&HSTRING::from(shortcut), STGM_READWRITE).unwrap();
            }
            link
        }
    }

    #[test]
    fn refreshes_after_update() {
        let dir = std::env::temp_dir().join(format!("feather-shortcut-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let (exe, other, shortcut) = (dir.join("Feather.exe"), dir.join("other.exe"), dir.join("Feather.lnk"));
        fs::write(&exe, "first version").unwrap();
        fs::write(&other, "another program").unwrap();
        unsafe {
            CoInitializeEx(None, COINIT_APARTMENTTHREADED).unwrap();
            let link = open(&shortcut);
            link.SetPath(&HSTRING::from(exe.as_path())).unwrap();
            link.SetWorkingDirectory(&HSTRING::from(dir.as_path())).unwrap();
            let file: IPersistFile = link.cast().unwrap();
            file.Save(&HSTRING::from(shortcut.as_path()), true).unwrap();
            file.SaveCompleted(PCWSTR::null()).unwrap();
        }
        assert!(!update(&shortcut, &exe).unwrap(), "nothing to do yet");
        fs::write(&exe, "second version, a bit longer").unwrap();
        assert!(!update(&shortcut, &other).unwrap(), "belongs to another program");
        assert!(update(&shortcut, &exe).unwrap());
        assert!(!update(&shortcut, &exe).unwrap(), "only once per update");

        let (mut path, mut folder) = ([0; 1024], [0; 1024]);
        unsafe {
            let link = open(&shortcut);
            link.GetPath(&mut path, std::ptr::null_mut(), SLGP_RAWPATH.0 as u32).unwrap();
            link.GetWorkingDirectory(&mut folder).unwrap();
        }
        let text = |s: &[u16]| PathBuf::from(String::from_utf16_lossy(s.split(|c| *c == 0).next().unwrap()));
        assert!(same_file(&text(&path), &exe) && same_file(&text(&folder), &dir), "the rest stays");
        let _ = fs::remove_dir_all(&dir);
    }
}
