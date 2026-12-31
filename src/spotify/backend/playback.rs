//! Starting songs.

use super::{ANY_INDEX, Backend, reports::is_list};
use crate::{lineup, local, model::Track, spotify::EngineState};
use std::time::Duration;

impl Backend {
    /// Whether Soloist can play; if not, the user is told why.
    pub(super) fn ready(&self) -> bool {
        if self.info.state == EngineState::Ready {
            return true;
        }
        self.toast(match self.info.state {
            EngineState::NeedKey => "Add your Soloist key in Settings to play music.",
            EngineState::Unpaired => "Pick \"Feather\" from the devices list in a Spotify app first.",
            EngineState::Downloading | EngineState::Starting => "The player is still starting.",
            _ => "The player isn't running. Check Settings.",
        });
        false
    }

    /// Play these songs, starting with the one at `index`. `key` is the page they're on.
    pub(super) async fn play(&mut self, key: String, tracks: Vec<Track>, index: usize) {
        // Local files play without Spotify.
        if key != "local" && !self.ready() {
            return;
        }
        let shuffle = self.settings.shuffle;
        let Some(first) = first_to_play(&tracks, index, shuffle) else {
            return self.toast("Nothing playable here.");
        };
        for t in tracks.iter().filter(|t| !t.uri.is_empty()) {
            self.remember(t);
        }
        // Songs picked from search or home play like on Spotify: that song, then autoplay radio.
        let radio = key != "local" && !is_list(&key);
        self.lineup.start(&key, &tracks, &first, shuffle, radio);
        self.radio.new_batch();
        let kind = if radio { "radio" } else { "list" };
        log::info!("play {key}: \"{}\" (shuffle {shuffle}, {kind}, {} tracks)", first.name, tracks.len());
        self.pb.context = Some(key);
        self.start_track(first).await;
        self.top_up_radio();
    }

    /// Play this song now, and the lineup after it.
    pub(super) async fn start_track(&mut self, t: Track) {
        match local::path_of(&t.uri) {
            Some(path) => self.start_file(&t, path),
            None => self.start_on_spotify(t).await,
        }
    }

    /// Hand Spotify the lineup, starting with this song.
    async fn start_on_spotify(&mut self, t: Track) {
        self.files.leave();
        if !self.ready() {
            self.pb.playing = false;
            return self.emit_playback();
        }
        self.steering.handoff = None;
        let restore = self.flush_stale_queue().await;
        // Spotify gets the list up to the next local file; that one is started from here.
        let uris: Vec<String> = self.lineup.uris_from(&t).into_iter().take_while(|u| !local::is_local(u)).collect();
        self.show_started(&t);
        self.pb.loading = true;
        self.emit_playback();

        self.away.since = None;
        // Spotify's shuffle stays off: the list above is already in shuffled order.
        self.engine.set_shuffle(false);
        self.engine.activate();
        let device = self.api.device_id().await;
        match self.api.start_playback(device.as_deref(), &uris).await {
            Ok(()) => self.lineup.sent(uris),
            Err(e) => {
                // Play just this track; the rest is sent again when it ends.
                log::warn!("Web API play failed, using Soloist directly: {e:#}");
                self.engine.play_song(&t.uri);
                self.lineup.sent(vec![t.uri]);
            }
        }
        if let Some(volume) = restore {
            tokio::time::sleep(Duration::from_millis(400)).await;
            self.engine.set_volume(volume);
        }
    }

    /// Show this song as playing from its start. It's one of ours, so there's nothing to put
    /// right.
    pub(super) fn show_started(&mut self, t: &Track) {
        self.steering.fix_at = None;
        self.steering.foreign = false;
        self.pb.track = Some(self.full(t));
        self.pb.playing = true;
        self.pb.loading = false;
        self.pb.set_position(0);
    }

    /// Skip through old entries in Spotify's own queue with the volume down. Returns the
    /// volume to restore once the new playback has started.
    async fn flush_stale_queue(&mut self) -> Option<u32> {
        let n = std::mem::take(&mut self.steering.stale);
        if n == 0 {
            return None;
        }
        log::info!("clearing {n} old tracks from Spotify's queue");
        let volume = self.volume_percent();
        self.engine.set_volume(0);
        for _ in 0..n {
            self.engine.skip_next();
        }
        tokio::time::sleep(Duration::from_millis(220 * n.min(100) as u64 + 300)).await;
        Some(volume)
    }
}

/// The song at `index`, or the next one that can be played. For `ANY_INDEX` it's the first, or a
/// random one with shuffle on.
fn first_to_play(tracks: &[Track], index: usize, shuffle: bool) -> Option<Track> {
    if index != ANY_INDEX {
        return tracks.iter().skip(index).find(|t| t.playable()).cloned();
    }
    let mut playable: Vec<&Track> = tracks.iter().filter(|t| t.playable()).collect();
    if shuffle {
        lineup::shuffle_in_place(&mut playable);
    }
    playable.first().copied().cloned()
}
