//! Spotify's headless Connect player. They don't want it redistributed, so it's downloaded from
//! their CDN. Builds stop working after 90 days. Controlled over a local WebSocket.

mod account;
mod commands;
mod engine;
mod install;
mod process;
mod setup;

pub use account::Account;
pub use engine::{Engine, EngineEvent};
pub use install::{download, needs_update, version};
pub use setup::{pair, save_key};

use crate::config;
use std::path::PathBuf;

/// The name in Spotify's list of devices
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
