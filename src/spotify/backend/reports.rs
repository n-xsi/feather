//! What Soloist reports about itself and what it plays.

use super::{Backend, News};
use crate::{
    clock,
    lineup::Change,
    model::Track,
    spotify::{
        EngineState, Repeat,
        api::{context_key, track_of},
    },
};
use serde_json::Value;
use std::time::{Duration, Instant};

/// Spotify's suggestions kept.
const SUGGESTED_MAX: usize = 30;

impl Backend {
    pub(super) fn on_report(&mut self, v: &Value) {
        let kind = v["type"].as_str().unwrap_or("");
        // While a file on this PC plays, what Spotify's player does isn't what's on.
        if self.files.on && matches!(kind, "playback_state" | "track_changed" | "playback_changed" | "position_sync") {
            return;
        }
        if let Some(active) = v["is_active"].as_bool() {
            self.set_active(active);
        }
        match kind {
            "auth_state" => return self.on_auth_state(v["logged_in"].as_bool().unwrap_or(false)),
            "error" => return self.on_error(v["message"].as_str().unwrap_or("")),
            "playback_state" => self.on_playback_state(v),
            "track_changed" => {
                if let Some(item) = v.get("item") {
                    self.apply_track(item);
                    self.pb.set_position(0);
                }
                self.engine.get_queue();
            }
            "playback_changed" => self.apply_status(v),
            "position_sync" => self.apply_position(v),
            "volume_changed" => {
                self.apply_volume(v);
                self.settings.volume = self.pb.volume;
            }
            "options_changed" => self.apply_options(v),
            "context_changed" => self.apply_context(v),
            "queue_changed" => self.on_queue_changed(v),
            "device_changed" => {}
            _ => return,
        }
        self.emit_playback();
    }

    fn on_auth_state(&mut self, signed_in: bool) {
        let state = if signed_in { EngineState::Ready } else { EngineState::Unpaired };
        if self.info.state != state {
            self.set_engine(state);
            if signed_in {
                self.engine.get_state();
                self.engine.get_queue();
            }
        }
    }

    fn on_error(&mut self, message: &str) {
        log::warn!("soloist error: {message}");
        if message.contains("authentication") {
            self.set_engine(EngineState::Unpaired);
        } else if !message.is_empty() {
            self.toast(format!("Soloist: {message}"));
        }
    }

    fn on_playback_state(&mut self, v: &Value) {
        self.apply_status(v);
        if let Some(item) = v.get("item").filter(|i| i.is_object()) {
            self.apply_track(item);
        }
        self.apply_context(v);
        self.apply_position(v);
        self.apply_volume(v);
        self.apply_options(v);
        // The answer to `fix_asked`: decide now, with what Soloist just said.
        if self.steering.fix_asked && self.steering.fix_at.is_none() {
            self.steering.fix_at = Some(Instant::now());
        }
    }

    fn apply_status(&mut self, v: &Value) {
        let Some(status) = v["status"].as_str() else { return };
        self.pb.set_position(self.pb.position_now());
        self.pb.playing = matches!(status, "playing" | "buffering");
        self.pb.loading = status == "buffering";
        self.idle = status == "idle";
    }

    fn apply_position(&mut self, v: &Value) {
        let Some(p) = v.get("position") else { return };
        let at = p["position_ms"].as_u64().unwrap_or(0);
        let since = p["timestamp_ms"].as_u64().unwrap_or(0);
        let speed = p["speed"].as_f64().unwrap_or(0.0);
        // It has played on since the report was written, unless the clocks don't agree.
        let age = clock::now_ms().saturating_sub(since);
        let on = if since > 0 && age < 60_000 { (age as f64 * speed.max(0.0)) as u64 } else { 0 };
        self.pb.set_position(at + on);
    }

    fn apply_volume(&mut self, v: &Value) {
        if let Some(percent) = v["volume"].as_f64() {
            self.pb.volume = (percent / 100.0) as f32;
        }
    }

    fn apply_options(&mut self, v: &Value) {
        let Some(options) = v.get("options") else { return };
        // Shuffle is done by Feather (Spotify's own shuffle repeats the same order), so Spotify's
        // flag is expected to be off and isn't mirrored.
        self.pb.shuffle = self.settings.shuffle;
        if let Some(repeat) = options["repeat"].as_str() {
            self.pb.repeat = match repeat {
                "context" => Repeat::All,
                "track" => Repeat::One,
                _ => Repeat::Off,
            };
        }
    }

    fn apply_context(&mut self, v: &Value) {
        let Some(uri) = v["context"]["uri"].as_str() else { return };
        let key = context_key(uri);
        // Feather only ever sends plain track lists, so a real context means playback was
        // started from another Spotify app: follow it and stop managing the lineup.
        if self.lineup.managed {
            if !is_list(&key) {
                return;
            }
            log::info!("playback taken over elsewhere ({key})");
            self.lineup.release();
            self.steering.fix_at = None;
        }
        self.pb.context = Some(key);
    }

    fn on_queue_changed(&mut self, v: &Value) {
        let empty = Vec::new();
        let coming = v["upcoming"].as_array().unwrap_or(&empty);
        let from = |source: &'static str| coming.iter().filter(move |e| e["source"].as_str() == Some(source));
        let tracks = |source: &'static str| -> Vec<Track> {
            from(source).filter_map(|e| track_of(e.get("item").unwrap_or(e))).map(|t| self.full(&t)).collect()
        };
        let mut suggested = tracks("autoplay");
        suggested.truncate(SUGGESTED_MAX);
        if self.lineup.managed {
            // Feather never adds to Spotify's queue, so anything there is left over.
            self.steering.stale = from("queue").count();
        } else {
            (self.pb.queue, self.pb.upcoming) = (tracks("queue"), tracks("context"));
            self.pb.radio = false;
            self.steering.stale = 0;
        }
        self.radio.suggested = suggested;
    }

    /// Soloist plays this now.
    fn apply_track(&mut self, item: &Value) {
        let Some(t) = track_of(item) else { return };
        let same = self.pb.track.as_ref().is_some_and(|c| c.uri == t.uri);
        let known = self.known.get(&t.uri).cloned();
        let in_full = known.is_some();
        // For the song that was on already, what an earlier lookup found is kept.
        if in_full || !same {
            self.pb.track = Some(known.unwrap_or_else(|| t.clone()));
        }
        if same {
            return;
        }
        self.new_play();
        self.follow(&t.uri);
        if !t.id.is_empty() && t.kind == "track" {
            if !in_full {
                let (id, tell) = (t.id.clone(), self.tell.clone());
                self.spawn_quiet(move |a| async move {
                    let _ = tell.send(News::TrackInfo(a.track(&id).await?.into()));
                    Ok(())
                });
            }
            self.spawn_quiet(move |a| async move { a.check_saved(vec![t.id]).await });
        }
    }

    /// Move the lineup along with the song that has started, or plan to go back to it when that
    /// isn't one of ours.
    fn follow(&mut self, uri: &str) {
        if self.steering.handoff.take().is_some_and(|u| u != uri) {
            log::info!("handed-off track was skipped");
        }
        let foreign = self.lineup.on_track(uri) == Change::Foreign;
        self.top_up_radio();
        self.steering.foreign = foreign;
        if foreign && !self.pb.elsewhere && self.lineup.managed && self.lineup.upcoming().next().is_some() {
            // Spotify played something we didn't send (an old queue entry). Put our next
            // track back unless another app takes over in the meantime.
            log::info!("unexpected track {uri}, returning to the lineup");
            self.steering.fix_at = Some(Instant::now() + Duration::from_millis(700));
            self.steering.fix_asked = false;
        }
    }
}

/// Whether a key is for a list of songs with a page of its own.
pub(super) fn is_list(key: &str) -> bool {
    key == "liked" || ["playlist:", "album:", "artist:"].iter().any(|kind| key.starts_with(kind))
}
