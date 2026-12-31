//! Feather's folders, and small helpers for files.

use super::{APP_ID, is_preview};
use std::{
    fs::{self, File},
    hash::{DefaultHasher, Hash, Hasher},
    io::{self, Write},
    path::{Path, PathBuf},
    sync::OnceLock,
    time::{SystemTime, UNIX_EPOCH},
};

/// What the app's folders are called.
const FOLDER: &str = if cfg!(windows) { "Feather" } else { APP_ID };

const OLD_FOLDER: &str = "Resona";

/// Whether the app was here before its name changed.
pub fn had_old_name() -> bool {
    data_dir().ends_with(OLD_FOLDER)
}

/// Roaming app data: settings and login.
pub fn data_dir() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| app_dir(dirs::config_dir().unwrap_or_else(std::env::temp_dir))).clone()
}

/// Local cache root.
pub fn cache_root() -> PathBuf {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| app_dir(dirs::cache_dir().unwrap_or_else(std::env::temp_dir))).clone()
}

/// `base\Feather`; previews use `base\Feather-preview` so they never touch real data.
fn app_dir(base: PathBuf) -> PathBuf {
    if is_preview() { base.join(format!("{FOLDER}-preview")) } else { real_dir(&base) }
}

/// Before 0.6.0 the app was called Resona. Whoever had it then keeps that folder: Spotify's player
/// stays paired only as long as its folder stays the same.
fn real_dir(base: &Path) -> PathBuf {
    let old = base.join(OLD_FOLDER);
    if old.is_dir() { old } else { base.join(FOLDER) }
}

pub fn image_dir() -> PathBuf {
    cache_root().join("images")
}

pub fn json_dir() -> PathBuf {
    cache_root().join("data")
}

/// Write a file only the user can read, for logins. (Windows' app data folder already is.)
pub fn write_private(path: &Path, text: &str) -> io::Result<()> {
    let mut o = File::options();
    o.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut o, 0o600);
    let mut f = o.open(path)?;
    // The mode above is only for new files; earlier versions left theirs readable by everyone.
    #[cfg(unix)]
    f.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o600))?;
    f.write_all(text.as_bytes())
}

/// A file name for any text, such as an address.
pub fn hash_name(s: &str) -> String {
    let mut h = DefaultHasher::new();
    s.hash(&mut h);
    format!("{:016x}", h.finish())
}

pub fn dir_size(p: &Path) -> u64 {
    let Ok(rd) = fs::read_dir(p) else { return 0 };
    rd.flatten()
        .map(|e| match e.metadata() {
            Ok(m) if m.is_dir() => dir_size(&e.path()),
            Ok(m) => m.len(),
            Err(_) => 0,
        })
        .sum()
}

pub fn clear_dir(p: &Path) {
    let _ = fs::remove_dir_all(p);
    let _ = fs::create_dir_all(p);
}

/// Delete the oldest files in `dir` until it is under `limit` bytes.
pub fn trim_dir(dir: &Path, limit: u64) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    let mut files: Vec<(SystemTime, u64, PathBuf)> = rd
        .flatten()
        .filter_map(|e| {
            let m = e.metadata().ok()?;
            m.is_file().then(|| (m.modified().unwrap_or(UNIX_EPOCH), m.len(), e.path()))
        })
        .collect();
    let mut total: u64 = files.iter().map(|f| f.1).sum();
    if total <= limit {
        return;
    }
    files.sort_by_key(|f| f.0);
    for (_, len, path) in files {
        if total <= limit {
            break;
        }
        if fs::remove_file(&path).is_ok() {
            total = total.saturating_sub(len);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_old_folder_stays_in_use() {
        let base = std::env::temp_dir().join(format!("feather-dirs-{}", std::process::id()));
        assert_eq!(real_dir(&base), base.join(FOLDER));
        fs::create_dir_all(base.join("Resona")).unwrap();
        assert_eq!(real_dir(&base), base.join("Resona"));
        let _ = fs::remove_dir_all(&base);
    }

    #[cfg(unix)]
    #[test]
    fn logins_are_private() {
        use std::os::unix::fs::PermissionsExt;
        let path = std::env::temp_dir().join(format!("feather-private-{}", std::process::id()));
        fs::write(&path, "an older, longer login").unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(0o644)).unwrap();
        write_private(&path, "new").unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), "new");
        assert_eq!(fs::metadata(&path).unwrap().permissions().mode() & 0o777, 0o600);
        let _ = fs::remove_file(&path);
    }
}
