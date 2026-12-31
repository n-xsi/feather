//! Spotify Soloist, the official headless Spotify Connect player, run as a hidden child process.
//! Feather downloads it from Spotify's CDN into its own folder (Spotify asks third parties not to
//! redistribute the binary), keeps it updated (builds expire after 90 days), and talks to it over
//! its local WebSocket API.

mod commands;
mod engine;
mod install;
mod process;
mod setup;

pub use engine::{Engine, EngineEvent};
pub use install::{download, needs_update, version};
pub use setup::{pair, save_key};

use crate::config;
use std::path::PathBuf;

/// What Spotify's apps show in their list of devices.
pub const DEVICE_NAME: &str = "Feather";

const EXE_NAME: &str = if cfg!(windows) { "soloist.exe" } else { "soloist" };

fn root() -> PathBuf {
    config::cache_root().join("soloist")
}

fn bin_dir() -> PathBuf {
    root().join("bin")
}

pub fn exe() -> PathBuf {
    bin_dir().join(EXE_NAME)
}

fn data_dir() -> PathBuf {
    root().join("data")
}

pub fn cache_dir() -> PathBuf {
    root().join("cache")
}

fn log_path() -> PathBuf {
    config::cache_root().join("soloist.log")
}
