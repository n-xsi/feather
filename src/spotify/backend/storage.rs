//! What Feather keeps on disk to load faster, and clearing it.

use super::Backend;
use crate::{
    config, soloist,
    spotify::{CacheSizes, Ev},
};
use tokio::task::spawn_blocking;

impl Backend {
    pub(super) fn cache_info(&self) {
        let api = self.api.clone();
        spawn_blocking(move || {
            api.emit(Ev::CacheInfo(CacheSizes {
                audio: config::dir_size(&soloist::cache_dir()),
                images: config::dir_size(&config::image_dir()),
                data: config::dir_size(&config::json_dir()),
            }));
        });
    }

    pub(super) async fn clear_cache(&mut self) {
        let was_running = self.engine.running();
        self.engine.stop().await;
        let clear = || {
            [config::image_dir(), config::json_dir(), soloist::cache_dir()].iter().for_each(|d| config::clear_dir(d))
        };
        let _ = spawn_blocking(clear).await;
        self.toast("Cache cleared");
        self.cache_info();
        if was_running {
            self.start_engine(false).await;
        }
    }
}
