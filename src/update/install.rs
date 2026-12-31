//! Downloading a release and putting its program in place of this one.

#[cfg(target_os = "macos")]
use super::program::bundle;
#[cfg(not(target_os = "macos"))]
use super::program::exe;
use super::release::{Release, client};
use crate::config;
use anyhow::{Context as _, Result, bail};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::Read as _,
    path::{Path, PathBuf},
};

/// The program's name inside the release's zip.
#[cfg(not(target_os = "macos"))]
const BIN_NAME: &str = if cfg!(windows) { "feather.exe" } else { config::APP_ID };
/// On macOS it's a folder.
#[cfg(target_os = "macos")]
const BIN_NAME: &str = "Feather.app";

fn work_dir() -> PathBuf {
    config::cache_root().join("update")
}

/// What an update replaces.
#[cfg(not(target_os = "macos"))]
fn installed() -> Result<PathBuf> {
    Ok(exe()?)
}

#[cfg(target_os = "macos")]
fn installed() -> Result<PathBuf> {
    bundle().context("this isn't Feather.app")
}

/// Where the running program goes while the new one takes its place.
fn old_exe(exe: &Path) -> PathBuf {
    let stem = exe.file_stem().and_then(|s| s.to_str()).unwrap_or("feather");
    exe.with_file_name(match () {
        _ if cfg!(windows) => format!("{stem}.old.exe"),
        _ if cfg!(target_os = "macos") => format!("{stem}.old.app"),
        _ => format!("{stem}.old"),
    })
}

/// Remove what an earlier update left behind.
pub fn cleanup() {
    if let Ok(exe) = installed() {
        remove(&old_exe(&exe));
    }
    let _ = fs::remove_dir_all(work_dir());
}

fn remove(program: &Path) {
    let _ = if program.is_dir() { fs::remove_dir_all(program) } else { fs::remove_file(program) };
}

/// Replace this program with the one in `r`; `progress` is told the bytes done and in total.
pub fn install(r: &Release, progress: impl Fn(u64, u64)) -> Result<()> {
    download_and_swap(r, &installed()?, progress)?;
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

/// Take the app out of the zip, with what macOS has to find in it: links and permissions.
#[cfg(target_os = "macos")]
fn unpack(zip: Vec<u8>, to: &Path) -> Result<()> {
    let dir = to.parent().context("no folder to unpack in")?;
    let file = dir.join("update.zip");
    fs::write(&file, zip)?;
    ditto(&["-x".as_ref(), "-k".as_ref(), file.as_ref(), dir.as_ref()])?;
    if !to.join("Contents/MacOS").is_dir() {
        bail!("{BIN_NAME} is missing from the download");
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn ditto(args: &[&std::ffi::OsStr]) -> Result<()> {
    let out = std::process::Command::new("ditto").args(args).output()?;
    if !out.status.success() {
        bail!("{}", String::from_utf8_lossy(&out.stderr).trim());
    }
    Ok(())
}

/// Take the program out of the zip.
#[cfg(not(target_os = "macos"))]
fn unpack(zip: Vec<u8>, to: &Path) -> Result<()> {
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(zip)).context("not a valid zip")?;
    let name = zip
        .file_names()
        .filter_map(|n| n.ok().map(|n| n.into_owned()))
        .find(|n| n.rsplit(['/', '\\']).next() == Some(BIN_NAME))
        .with_context(|| format!("{BIN_NAME} is missing from the download"))?;
    std::io::copy(&mut zip.by_name(&name)?, &mut fs::File::create(to)?)?;
    Ok(())
}

/// Move the running program aside and put the new one in its place.
fn swap(new: &Path, exe: &Path) -> Result<()> {
    let old = old_exe(exe);
    remove(&old);
    fs::rename(exe, &old).context("couldn't replace the program file (is the folder read-only?)")?;
    if let Err(e) = put(new, exe) {
        remove(exe);
        let _ = fs::rename(&old, exe);
        return Err(e).context("couldn't write the new version");
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn put(new: &Path, app: &Path) -> Result<()> {
    ditto(&[new.as_ref(), app.as_ref()])
}

#[cfg(not(target_os = "macos"))]
fn put(new: &Path, exe: &Path) -> Result<()> {
    fs::copy(new, exe)?;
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

    #[cfg(target_os = "macos")]
    #[test]
    fn an_update_replaces_the_whole_app() {
        let dir = std::env::temp_dir().join(format!("feather-app-test-{}", std::process::id()));
        let app = |at: &str, says: &str| {
            let app = dir.join(at).join(BIN_NAME);
            fs::create_dir_all(app.join("Contents/MacOS")).unwrap();
            fs::write(app.join("Contents/MacOS/Feather"), says).unwrap();
            app
        };
        let (running, published) = (app("Applications", "old"), app("release", "new"));
        let zip = dir.join("release.zip");
        ditto(&["-c".as_ref(), "-k".as_ref(), "--keepParent".as_ref(), published.as_ref(), zip.as_ref()]).unwrap();

        let new = dir.join("work").join(BIN_NAME);
        fs::create_dir_all(dir.join("work")).unwrap();
        unpack(fs::read(&zip).unwrap(), &new).unwrap();
        swap(&new, &running).unwrap();

        let says = |app: &Path| fs::read_to_string(app.join("Contents/MacOS/Feather")).unwrap();
        assert_eq!(says(&running), "new");
        assert_eq!(says(&old_exe(&running)), "old");

        assert!(swap(&dir.join("missing.app"), &running).is_err());
        assert_eq!(says(&running), "new", "it's back after a failure");
        let _ = fs::remove_dir_all(&dir);
    }

    /// Installs the latest published release over a dummy exe. Needs the network:
    /// `cargo test --release -- --ignored`.
    #[cfg(not(target_os = "macos"))]
    #[test]
    #[ignore]
    fn installs_latest_release() {
        use crate::update::release::latest;
        use std::cell::Cell;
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
