//! Downloading a release and putting its program in place of this one.

use super::{
    program::exe,
    release::{Release, client},
};
use crate::config;
use anyhow::{Context as _, Result, anyhow, bail};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::{self, Cursor, Read},
    path::{Path, PathBuf},
};
use zip::ZipArchive;

/// The program's name inside the release's zip.
const BIN_NAME: &str = if cfg!(windows) { "feather.exe" } else { config::APP_ID };

fn work_dir() -> PathBuf {
    config::cache_root().join("update")
}

/// Where the running program goes while the new one takes its place.
fn old_exe(exe: &Path) -> PathBuf {
    let stem = exe.file_stem().and_then(|s| s.to_str()).unwrap_or("feather");
    exe.with_file_name(if cfg!(windows) { format!("{stem}.old.exe") } else { format!("{stem}.old") })
}

/// Remove what an earlier update left behind.
pub fn cleanup() {
    if let Ok(exe) = exe() {
        let _ = fs::remove_file(old_exe(&exe));
    }
    let _ = fs::remove_dir_all(work_dir());
}

/// Replace this program with the one in `r`; `progress` is told the bytes done and in total.
pub fn install(r: &Release, progress: impl Fn(u64, u64)) -> Result<()> {
    download_and_swap(r, &exe()?, progress)?;
    #[cfg(windows)]
    list_app("DisplayVersion", &r.version);
    Ok(())
}

fn download_and_swap(r: &Release, exe: &Path, progress: impl Fn(u64, u64)) -> Result<()> {
    let dir = work_dir();
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir)?;
    let new = dir.join(BIN_NAME);
    unpack(download(r, progress)?, &new)?;
    swap(&new, exe)?;
    let _ = fs::remove_dir_all(&dir);
    Ok(())
}

/// The release's zip, checked against its published checksum.
fn download(r: &Release, progress: impl Fn(u64, u64)) -> Result<Vec<u8>> {
    let http = client()?;
    let mut answer = http.get(&r.zip_url).send()?.error_for_status()?;
    let total = answer.content_length().unwrap_or(r.size);
    let mut zip = Vec::with_capacity(total as usize);
    let mut part = vec![0; 64 * 1024];
    loop {
        let n = answer.read(&mut part)?;
        if n == 0 {
            break;
        }
        zip.extend_from_slice(&part[..n]);
        progress(zip.len() as u64, total);
    }

    let Some(sha_url) = &r.sha_url else { bail!("the release has no checksum file") };
    let published = http.get(sha_url).send()?.error_for_status()?.text()?;
    let expected = published.split_whitespace().next().unwrap_or_default().to_ascii_lowercase();
    let actual: String = Sha256::digest(&zip).iter().map(|b| format!("{b:02x}")).collect();
    if expected != actual {
        bail!("the download is damaged (checksum mismatch)");
    }
    Ok(zip)
}

/// Take the program out of the zip.
fn unpack(zip: Vec<u8>, to: &Path) -> Result<()> {
    let mut zip = ZipArchive::new(Cursor::new(zip)).context("not a valid zip")?;
    let name = zip
        .file_names()
        .filter_map(|n| n.ok().map(|n| n.into_owned()))
        .find(|n| n.rsplit(['/', '\\']).next() == Some(BIN_NAME))
        .ok_or_else(|| anyhow!("{BIN_NAME} is missing from the download"))?;
    io::copy(&mut zip.by_name(&name)?, &mut File::create(to)?)?;
    Ok(())
}

/// Move the running program aside and put the new one in its place.
fn swap(new: &Path, exe: &Path) -> Result<()> {
    let old = old_exe(exe);
    let _ = fs::remove_file(&old);
    fs::rename(exe, &old).context("couldn't replace the program file (is the folder read-only?)")?;
    if let Err(e) = fs::copy(new, exe) {
        let _ = fs::rename(&old, exe);
        return Err(e).context("couldn't write the new version");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(exe, fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

/// If Feather was installed with its installer, change what Windows' list of apps says about it.
#[cfg(windows)]
pub fn list_app(name: &str, value: &str) {
    use std::ptr::null_mut;
    use windows_sys::Win32::System::Registry::{
        HKEY_CURRENT_USER, KEY_SET_VALUE, REG_SZ, RegCloseKey, RegOpenKeyExW, RegSetValueExW,
    };
    /// The installer's key (its AppId, see installer/feather.iss).
    const KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{D9E05330-9B48-4FB9-BBD0-120B39FE3973}_is1";
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (path, name, data) = (wide(KEY), wide(name), wide(value));
    // Safety: the strings end in 0 and outlive the calls, and the size given is the data's.
    unsafe {
        let mut key = null_mut();
        // It isn't there when Feather wasn't installed with the installer.
        if RegOpenKeyExW(HKEY_CURRENT_USER, path.as_ptr(), 0, KEY_SET_VALUE, &mut key) == 0 {
            RegSetValueExW(key, name.as_ptr(), 0, REG_SZ, data.as_ptr().cast(), size_of_val(&data[..]) as u32);
            RegCloseKey(key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::update::release::latest;
    use std::cell::Cell;

    /// Installs the latest published release over a dummy exe. Needs the network:
    /// `cargo test --release -- --ignored`.
    #[test]
    #[ignore]
    fn installs_latest_release() {
        let dir = std::env::temp_dir().join(format!("feather-update-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let exe = dir.join(BIN_NAME);
        fs::write(&exe, b"old build").unwrap();

        let r = latest("0.0.0").unwrap().expect("a published release");
        let seen = Cell::new(0u64);
        download_and_swap(&r, &exe, |done, _| seen.set(done)).unwrap();

        assert!(seen.get() > 0, "progress was reported");
        assert_eq!(fs::read(old_exe(&exe)).unwrap(), b"old build");
        let new = fs::read(&exe).unwrap();
        let magic: &[u8] = if cfg!(windows) { b"MZ" } else { b"\x7fELF" };
        assert!(new.len() > 1_000_000 && new.starts_with(magic), "this platform's program is in place");
        let _ = fs::remove_dir_all(&dir);
    }
}
