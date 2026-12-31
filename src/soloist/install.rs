//! Getting Soloist from Spotify, and knowing when it's time for a newer build.

use super::{EXE_NAME, bin_dir, exe, process::hidden, root};
use crate::clock;
use anyhow::{Context as _, Result, anyhow};
use std::{
    path::{Path, PathBuf},
    process::ExitStatus,
    time::Duration,
};
use tokio::{fs, process::Command};

/// Spotify's build for this platform (listed at developer.spotify.com/documentation/soloist).
#[cfg(windows)]
const DOWNLOAD_URL: &str = "https://soloist-builds.spotifycdn.com/soloist_release_windows_x86_64.zip";
/// (There's none for Macs with an Intel processor.)
#[cfg(all(target_os = "macos", target_arch = "aarch64"))]
const DOWNLOAD_URL: &str = "https://soloist-builds.spotifycdn.com/soloist_release_osx_arm64.tar.gz";
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const DOWNLOAD_URL: &str = "https://soloist-builds.spotifycdn.com/soloist_release_x86_64.tar.gz";
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
const DOWNLOAD_URL: &str = "https://soloist-builds.spotifycdn.com/soloist_release_arm64.tar.gz";

/// Builds stop working 90 days after they're built; refresh a little before that.
const MAX_BUILD_AGE: Duration = Duration::from_secs(80 * 24 * 3600);

/// "soloist 2.0.0.24 build 1797012125 (20261211) ..." -> ("2.0.0.24", build time)
pub async fn version() -> Option<(String, u64)> {
    let out = hidden(Command::new(exe()).arg("--version")).output().await.ok()?;
    let s = String::from_utf8_lossy(&out.stdout).to_string();
    let mut it = s.split_whitespace();
    let _ = it.next()?;
    let ver = it.next()?.to_owned();
    let build = s.split_whitespace().skip_while(|w| *w != "build").nth(1).and_then(|b| b.parse().ok()).unwrap_or(0);
    Some((ver, build))
}

pub async fn needs_update() -> bool {
    match version().await {
        None => true,
        Some((_, built)) => built > 0 && clock::now_secs().saturating_sub(built) > MAX_BUILD_AGE.as_secs(),
    }
}

/// Download the current build for this platform from Spotify and install it in bin/.
pub async fn download(http: &reqwest::Client) -> Result<()> {
    let answer = http.get(DOWNLOAD_URL).timeout(Duration::from_secs(300)).send().await?;
    let bytes = answer.error_for_status()?.bytes().await?;
    let stage = root().join("download");
    let _ = fs::remove_dir_all(&stage).await;
    fs::create_dir_all(&stage).await?;
    let archive = stage.join(DOWNLOAD_URL.rsplit('/').next().unwrap_or("soloist"));
    fs::write(&archive, &bytes).await?;
    let unpacked = stage.join("x");
    fs::create_dir_all(&unpacked).await?;
    if !unpack(&archive, &unpacked).await?.success() {
        return Err(anyhow!("couldn't unpack the Soloist download"));
    }
    let new = find_file(&unpacked, EXE_NAME).with_context(|| format!("{EXE_NAME} missing from the download"))?;
    install(&new).await?;
    let _ = fs::remove_dir_all(&stage).await;
    Ok(())
}

async fn unpack(archive: &Path, to: &Path) -> std::io::Result<ExitStatus> {
    if cfg!(windows) {
        let (archive, to) = (archive.display(), to.display());
        let script = format!("Expand-Archive -LiteralPath '{archive}' -DestinationPath '{to}' -Force");
        hidden(Command::new("powershell").args(["-NoProfile", "-NonInteractive", "-Command", &script])).status().await
    } else {
        Command::new("tar").arg("-xzf").arg(archive).arg("-C").arg(to).status().await
    }
}

/// Put a new build in place. The old one may still be running, so it's moved aside rather than
/// overwritten.
async fn install(new: &Path) -> Result<()> {
    fs::create_dir_all(bin_dir()).await?;
    let old = bin_dir().join(if cfg!(windows) { "soloist.old.exe" } else { "soloist.old" });
    let _ = fs::remove_file(&old).await;
    let _ = fs::rename(exe(), &old).await;
    fs::copy(new, exe()).await?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(exe(), std::fs::Permissions::from_mode(0o755)).await?;
    }
    Ok(())
}

fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = find_file(&p, name) {
                return Some(f);
            }
        } else if p.file_name().is_some_and(|n| n.eq_ignore_ascii_case(name)) {
            return Some(p);
        }
    }
    None
}
