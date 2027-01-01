use super::{Backend, News};
use crate::{
    clock,
    model::Track,
    spotify::{
        EngineState, Repeat,
        api::{context_key, track_of},
    },
};
use serde_json::Value;
use std::time::{Duration, Instant};

const SUGGESTED_MAX: usize = 30;

impl Backend {
    pub(super) fn on_report(&mut self, v: &Value) {
        let kind = v["type"].as_str().unwrap_or("");
        // a local file is playing, not Spotify
        if self.files.on && matches!(kind, "playback_state" | "track_changed" | "playback_changed" | "position_sync") {
            return;
        }
        if let Some(active) = v["is_active"].as_bool() {
            self.set_active(active);
        }
        match kind {
            "playback_state" | "track_changed" if self.is_late(v) => return,
            "position_sync" | "context_changed" if self.steering.starting.is_some() => return,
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

    /// Not about the song we just started, see `Steering::starting`
    fn is_late(&mut self, v: &Value) -> bool {
        let Some((uri, _)) = &self.steering.starting else { return false };
        let Some(t) = v.get("item").and_then(track_of) else { return false };
        if t.uri != *uri {
            return true;
        }
        if v["type"] == "track_changed" {
            self.steering.starting = None;
        }
        false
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
        // this is the answer to `fix_asked`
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
        // the report is a little old by now, unless the clocks disagree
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
        // Spotify's shuffle repeats the same order, so we do it ourselves and its flag is always
        // off
        self.pb.shuffle = self.settings.shuffle;
        if let Some(repeat) = options["repeat"].as_str() {
            self.note_repeat(match repeat {
                "context" => Repeat::All,
                "track" => Repeat::One,
                _ => Repeat::Off,
            });
        }
    }

    fn apply_context(&mut self, v: &Value) {
        let Some(uri) = v["context"]["uri"].as_str() else { return };
        let key = context_key(uri);
        // we only send plain lists, so a real context means another app started this
        if self.lineup.managed {
            if !is_list(&key) {
                return;
            }
            log::info!("playback taken over elsewhere ({})", self.unless_private(&key));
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
        let (queue, list, mut similar) = (tracks("queue"), tracks("context"), tracks("autoplay"));
        let queued = from("queue").count();
        similar.truncate(SUGGESTED_MAX);
        if self.lineup.managed {
            // left over, the lineup doesn't use it
            self.steering.stale = queued;
            // before that they're for the last song
            if self.steering.starting.is_none() {
                self.lineup.suggest(similar);
            }
            self.add_similar();
            return;
        }
        self.steering.stale = 0;
        self.pb.queue = queue;
        self.pb.similar = list.is_empty() && !similar.is_empty();
        self.pb.upcoming = if self.pb.similar { similar } else { list };
        self.pb.rest_total = self.pb.upcoming.len();
        self.pb.started_from = None;
    }

    fn apply_track(&mut self, item: &Value) {
        let Some(t) = track_of(item) else { return };
        let same = self.pb.track.as_ref().is_some_and(|c| c.uri == t.uri);
        let known = self.known.get(&t.uri).cloned();
        let in_full = known.is_some();
        // keep the details we already looked up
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

    /// Plans to go back to the lineup if it isn't one of ours.
    fn follow(&mut self, uri: &str) {
        let handoff = self.steering.handoff.take();
        let handed = handoff.as_deref() == Some(uri);
        if handoff.is_some() && !handed {
            log::info!("handed-off track was skipped");
        }
        let foreign = !self.lineup.on_track(uri, handed);
        self.steering.foreign = foreign;
        if foreign && !self.pb.elsewhere && self.lineup.managed && self.lineup.next_song().is_some() {
            // probably an old queue entry. Go back, unless another app takes over meanwhile
            log::info!("unexpected track {}, returning to the lineup", self.unless_private(uri));
            self.steering.fix_at = Some(Instant::now() + Duration::from_millis(700));
            self.steering.fix_asked = false;
        }
        self.add_similar();
    }
}

/// Plays to its end. From search or home it's only the one song.
pub(super) fn is_list(key: &str) -> bool {
    let id = ["playlist:", "album:", "artist:"].iter().any(|kind| key.starts_with(kind));
    id || ["liked", "history", "local"].contains(&key)
}
