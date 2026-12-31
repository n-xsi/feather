//! What Feather keeps on this PC: settings, logins and caches, and where.

mod files;
mod json;
mod settings;

pub use files::{
    cache_root, clear_dir, data_dir, dir_size, had_old_name, hash_name, image_dir, json_dir, trim_dir, write_private,
};
pub use json::{json_age, load_json, remove_json, save_json, update_json};
pub use settings::{Settings, UpdateMode, valid_client_id};

/// What people call the computer Feather runs on.
#[cfg(target_os = "macos")]
macro_rules! computer {
    () => {
        "Mac"
    };
}
#[cfg(not(target_os = "macos"))]
macro_rules! computer {
    () => {
        "PC"
    };
}
pub(crate) use computer;

/// What the app is called on Linux and macOS where names have to differ: its command, menu entry, icon and
/// folders. On Linux, plain `feather` belongs to Feather Wallet.
pub const APP_ID: &str = "feather-player";

pub const REDIRECT_URI: &str = "http://127.0.0.1:8898/login";
pub const DASHBOARD_URL: &str = "https://developer.spotify.com/dashboard";
pub const SOLOIST_KEY_URL: &str = "https://developer.spotify.com/dashboard/soloist";

/// Whether this run only shows a page's layout (`FEATHER_PREVIEW=<page>`), with made-up music and
/// folders of its own, so it never touches real data.
pub fn is_preview() -> bool {
    std::env::var("FEATHER_PREVIEW").is_ok()
}
