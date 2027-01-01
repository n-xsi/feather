mod files;
mod json;
mod private;
mod settings;

pub use files::{
    cache_root, clear_dir, data_dir, dir_size, had_old_name, hash_name, image_dir, json_dir, trim_dir, write_private,
};
pub use json::{json_age, load_json, remove_json, save_json, update_json};
pub use private::Private;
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

/// For the command, icon and folders outside Windows. On Linux `feather` is Feather Wallet.
pub const APP_ID: &str = "feather-player";

pub const REDIRECT_URI: &str = "http://127.0.0.1:8898/login";
pub const DASHBOARD_URL: &str = "https://developer.spotify.com/dashboard";
pub const SOLOIST_KEY_URL: &str = "https://developer.spotify.com/dashboard/soloist";

/// `FEATHER_PREVIEW=<page>` has sample data and its own folder.
pub fn is_preview() -> bool {
    std::env::var("FEATHER_PREVIEW").is_ok()
}
