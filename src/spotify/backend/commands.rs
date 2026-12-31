//! What the UI can ask for.

use super::Backend;
use crate::{
    config::Settings,
    spotify::{Cmd, edit},
};
use std::time::{Duration, Instant};

/// Opening Home again within this time shows what's there, without loading it again.
const HOME_EVERY: Duration = Duration::from_secs(60);

impl Backend {
    pub(super) async fn handle(&mut self, c: Cmd) {
        match c {
            // Signing in and settings.
            Cmd::Login => self.login().await,
            Cmd::Logout => self.logout().await,
            Cmd::DesktopLogin => self.desktop_login(),
            Cmd::DesktopCancel => self.desktop_cancel(),
            Cmd::DesktopLogout => self.desktop_logout().await,
            Cmd::SaveClientId(id) => self.apply_settings(Settings { client_id: id, ..self.settings.clone() }).await,
            Cmd::SaveSoloistKey(key) => self.save_soloist_key(&key).await,
            Cmd::ApplySettings(s) => self.apply_settings(s).await,
            Cmd::CacheInfo => self.cache_info(),
            Cmd::ClearCache => self.clear_cache().await,
            Cmd::RestartEngine => self.restart_engine(false).await,
            Cmd::UpdateEngine => self.restart_engine(true).await,
            Cmd::Repair => self.repair().await,

            // Pages.
            Cmd::Home => self.open_home(),
            Cmd::Liked => self.spawn(|a| async move { a.liked().await }),
            Cmd::Playlist(id, snapshot) => self.spawn(move |a| async move { a.playlist(&id, snapshot).await }),
            Cmd::Album(id) => self.spawn(move |a| async move { a.album(&id).await }),
            Cmd::Artist(id) => self.spawn(move |a| async move { a.artist(&id).await }),
            Cmd::ArtistSongs(id) => self.spawn(move |a| async move { a.artist_songs(&id).await }),
            Cmd::Search(q) => self.spawn(move |a| async move { a.search(&q).await }),
            Cmd::Lyrics(t) => self.spawn_quiet(move |a| async move { a.lyrics(t).await }),
            Cmd::LocalScan(folders) => self.scan_files(folders),
            Cmd::History => self.show_history(),
            Cmd::ClearHistory => self.edit_history(|plays| plays.clear()),
            Cmd::ForgetPlay(at) => self.edit_history(|plays| plays.retain(|p| p.at != at)),

            // The library.
            Cmd::SetSaved(id, save) => self.spawn(move |a| async move { a.set_saved(&id, save).await }),
            Cmd::CheckSaved(ids) => self.spawn_quiet(move |a| async move { a.check_saved(ids).await }),
            Cmd::EditPlaylist { id, title, edit } => {
                let _ = self.edits.send(edit::Job { id, title, edit });
            }

            // Playing.
            Cmd::Play { key, tracks, index } => self.play(key, tracks, index).await,
            Cmd::PlayHere => self.play_here(),
            Cmd::TogglePause => self.toggle_pause().await,
            Cmd::SetPlaying(on) if on != self.pb.playing => self.toggle_pause().await,
            Cmd::SetPlaying(_) => {}
            Cmd::Next => self.next().await,
            Cmd::Prev => self.prev().await,
            Cmd::Seek(ms) => self.seek(ms),
            Cmd::Volume(v) => self.set_volume(v),
            Cmd::Shuffle(on) => self.set_shuffle(on),
            Cmd::Repeat(r) => self.set_repeat(r),

            // What plays next.
            Cmd::Enqueue(t) => self.enqueue(t, false),
            Cmd::PlayNext(t) => self.enqueue(t, true),
            Cmd::JumpQueue(i) => self.jump(|l| l.jump_queue(i)).await,
            Cmd::JumpNext(i) => self.jump(|l| l.jump_rest(i)).await,
            Cmd::Dequeue(i) => self.edit_lineup(|l| l.remove(i)),
            Cmd::RemoveNext(i) => self.edit_lineup(|l| l.remove_rest(i)),
            Cmd::QueueMove(from, to) => self.edit_lineup(|l| l.move_to(from, to)),
            Cmd::NextToQueue(i) => self.edit_lineup(|l| l.rest_to_queue(i)),
            Cmd::ClearQueue => self.edit_lineup(|l| l.clear()),

            // `run` stops before this.
            Cmd::Quit => {}
        }
    }

    fn open_home(&mut self) {
        if self.home_at.is_none_or(|t| t.elapsed() > HOME_EVERY) {
            self.home_at = Some(Instant::now());
            self.spawn(|a| async move { a.home().await });
            self.spawn_quiet(|a| async move { a.home_shelves().await });
        }
    }
}
