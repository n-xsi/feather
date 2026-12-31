//! Asking GitHub for the latest release.

use super::VERSION;
use anyhow::Result;
use reqwest::blocking::Client;
use serde::Deserialize;
use std::time::Duration;

/// The GitHub repository releases come from.
pub const REPO_URL: &str = env!("CARGO_PKG_REPOSITORY");

/// What the release's zip for this platform is called, after the version
/// (`feather-0.6.0-windows.zip`). `-windows-x64.zip` and `-linux-x86_64.zip` are what versions
/// before 0.6.0 look for: those zips have the program under its old name (see release.yml).
#[cfg(windows)]
const ASSET_SUFFIX: &str = "-windows.zip";
#[cfg(target_os = "macos")]
const ASSET_SUFFIX: &str = "-macos.zip";
#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
const ASSET_SUFFIX: &str = "-linux.zip";
#[cfg(all(target_os = "linux", target_arch = "aarch64"))]
const ASSET_SUFFIX: &str = "-linux-arm64.zip";

#[derive(Clone, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    /// The release page, for "What's new".
    pub url: String,
    pub(super) zip_url: String,
    pub(super) sha_url: Option<String>,
    pub(super) size: u64,
}

#[derive(Deserialize)]
struct GhRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<GhAsset>,
}

#[derive(Deserialize)]
struct GhAsset {
    name: String,
    browser_download_url: String,
    #[serde(default)]
    size: u64,
}

pub(super) fn client() -> Result<Client> {
    Ok(Client::builder()
        .user_agent(format!("Feather/{VERSION}"))
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(600))
        .build()?)
}

/// The latest release, if it's newer than `current` and has a zip for this platform.
pub(super) fn latest(current: &str) -> Result<Option<Release>> {
    let api = REPO_URL.replace("https://github.com/", "https://api.github.com/repos/");
    let rel: GhRelease = client()?
        .get(format!("{api}/releases/latest"))
        .header("Accept", "application/vnd.github+json")
        .send()?
        .error_for_status()?
        .json()?;
    if rel.draft || rel.prerelease {
        return Ok(None);
    }
    let version = rel.tag_name.trim_start_matches('v').to_owned();
    if !newer(&version, current) {
        return Ok(None);
    }
    let Some(zip) = rel.assets.iter().find(|a| a.name.ends_with(ASSET_SUFFIX)) else {
        return Ok(None);
    };
    let sha = rel.assets.iter().find(|a| a.name == format!("{}.sha256", zip.name));
    Ok(Some(Release {
        version,
        url: rel.html_url,
        zip_url: zip.browser_download_url.clone(),
        sha_url: sha.map(|a| a.browser_download_url.clone()),
        size: zip.size,
    }))
}

/// Whether version `a` is newer than `b` (both `major.minor.patch`; anything unparsable is not newer).
fn newer(a: &str, b: &str) -> bool {
    fn parse(v: &str) -> Option<(u64, u64, u64)> {
        let core = v.split(['-', '+']).next()?;
        let mut it = core.split('.').map(|p| p.parse::<u64>().ok());
        Some((it.next()??, it.next().flatten().unwrap_or(0), it.next().flatten().unwrap_or(0)))
    }
    matches!((parse(a), parse(b)), (Some(a), Some(b)) if a > b)
}

#[cfg(test)]
mod tests {
    use super::newer;

    #[test]
    fn compares_versions() {
        assert!(newer("0.2.0", "0.1.0"));
        assert!(newer("0.10.0", "0.9.9"));
        assert!(newer("1.0", "0.9.9"));
        assert!(!newer("0.1.0", "0.1.0"));
        assert!(!newer("0.1.0", "0.2.0"));
        assert!(!newer("latest", "0.1.0"));
        assert!(!newer("0.1.0-beta", "0.1.0"));
    }
}
