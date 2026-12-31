//! What Soloist can be told and asked. Nothing here waits for an answer: what comes of it is
//! reported as an event.

use super::Engine;
use serde_json::{Value, json};

impl Engine {
    fn command(&self, name: &str, details: Value) -> bool {
        let mut message = details;
        message["type"] = json!("command");
        message["command"] = json!(name);
        self.send(message)
    }

    /// Ask whether it's signed in.
    pub fn get_auth_state(&self) {
        self.command("get_auth_state", json!({}));
    }

    /// Ask what's playing, and where.
    pub fn get_state(&self) {
        self.command("get_state", json!({}));
    }

    /// Ask what plays next.
    pub fn get_queue(&self) {
        self.command("get_queue", json!({ "limit": 100 }));
    }

    /// Make this PC the device that plays.
    pub fn activate(&self) {
        self.command("activate", json!({}));
    }

    pub fn play(&self) {
        self.command("play", json!({}));
    }

    pub fn play_song(&self, uri: &str) {
        self.command("play", json!({ "uri": uri }));
    }

    pub fn pause(&self) {
        self.command("pause", json!({}));
    }

    pub fn skip_next(&self) {
        self.command("skip_next", json!({}));
    }

    pub fn skip_prev(&self) {
        self.command("skip_prev", json!({}));
    }

    /// False when it isn't connected.
    pub fn seek(&self, ms: u64) -> bool {
        self.command("seek", json!({ "position_ms": ms }))
    }

    pub fn set_volume(&self, percent: u32) {
        self.command("set_volume", json!({ "volume": percent }));
    }

    pub fn set_shuffle(&self, on: bool) {
        self.command("set_shuffle", json!({ "enabled": on }));
    }

    pub fn set_repeat(&self, list: bool, song: bool) {
        self.command("set_repeat_context", json!({ "enabled": list }));
        self.command("set_repeat_track", json!({ "enabled": song }));
    }

    pub fn add_to_queue(&self, uri: &str) {
        self.command("add_to_queue", json!({ "uri": uri }));
    }
}
