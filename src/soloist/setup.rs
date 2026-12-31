//! Giving Soloist its key, and pairing it with the user's account.

use super::{
    DEVICE_NAME, data_dir, exe,
    process::{hidden, spawn},
};
use anyhow::{Result, anyhow};
use std::{process::Stdio, time::Duration};
use tokio::{fs, io::AsyncWriteExt as _, process::Command};

/// Store the API key in Soloist's data dir (Soloist reads it from stdin and saves it itself).
pub async fn save_key(key: &str) -> Result<()> {
    fs::create_dir_all(data_dir()).await?;
    let mut child = hidden(
        Command::new(exe())
            .arg("setup-api-key")
            .arg("--data-dir")
            .arg(data_dir())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped()),
    )
    .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(key.trim().as_bytes()).await?;
        stdin.write_all(b"\n").await?;
    }
    let out = child.wait_with_output().await?;
    if out.status.success() {
        Ok(())
    } else {
        let msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
        Err(anyhow!(if msg.is_empty() { "Soloist didn't accept the key".to_string() } else { msg }))
    }
}

/// Run Soloist's pairing mode: it replaces the stored Connect session once the user picks
/// "Feather" in a Spotify app, then exits. The daemon must not be running.
pub async fn pair() -> Result<()> {
    let mut child = spawn(
        Command::new(exe())
            .args(["--device-name", DEVICE_NAME, "--pair", "--data-dir"])
            .arg(data_dir())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null()),
    )?;
    match tokio::time::timeout(Duration::from_secs(300), child.wait()).await {
        Ok(Ok(st)) if st.success() => Ok(()),
        Ok(Ok(st)) => Err(anyhow!("pairing failed (exit {})", st.code().unwrap_or(-1))),
        Ok(Err(e)) => Err(e.into()),
        Err(_) => Err(anyhow!("pairing timed out")),
    }
}
