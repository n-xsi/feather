//! The media controls, with everything behind them.

use super::{NAME, PATH, PLAYER};
use crate::{local, model::Track, spotify::Cmd};
use eframe::egui;
use std::{collections::HashMap, fs, path::Path, thread, time::Duration};
use zbus::{
    blocking::{Connection, Proxy},
    zvariant::OwnedValue,
};

/// A minute of silence: 8 kHz, 16 bit, mono.
fn silence() -> Vec<u8> {
    let len = 60 * 16_000u32;
    let mut wav = b"RIFF".to_vec();
    wav.extend((36 + len).to_le_bytes());
    wav.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    wav.extend(8000u32.to_le_bytes());
    wav.extend(16_000u32.to_le_bytes());
    wav.extend(b"\x02\0\x10\0data");
    wav.extend(len.to_le_bytes());
    wav.resize(wav.len() + len as usize, 0);
    wav
}

/// A silent song in this folder.
fn song(dir: &Path, name: &str) -> Track {
    let path = dir.join(name);
    fs::write(&path, silence()).unwrap();
    Track {
        uri: format!("{}{}", local::PREFIX, path.display()),
        name: name.into(),
        duration_ms: 60_000,
        kind: "track".into(),
        ..Default::default()
    }
}

/// Check again and again until it's true.
fn wait(what: &str, ok: impl Fn() -> bool) {
    for _ in 0..100 {
        if ok() {
            return;
        }
        thread::sleep(Duration::from_millis(50));
    }
    panic!("never happened: {what}");
}

/// Feather's player as another program sees it.
struct Remote(Connection);

impl Remote {
    /// Uncached, so each check asks Feather.
    fn get<T: TryFrom<OwnedValue>>(&self, property: &str) -> Option<T> {
        let what = (PLAYER, property);
        let answer =
            self.0.call_method(Some(NAME), PATH, Some("org.freedesktop.DBus.Properties"), "Get", &what).ok()?;
        T::try_from(answer.body().deserialize::<OwnedValue>().ok()?).ok()
    }
    fn status(&self) -> String {
        self.get("PlaybackStatus").unwrap_or_default()
    }
    fn title(&self) -> String {
        let song: HashMap<String, OwnedValue> = self.get("Metadata").unwrap_or_default();
        song.get("xesam:title").and_then(|t| t.downcast_ref::<String>().ok()).unwrap_or_default()
    }
    fn position(&self) -> i64 {
        self.get("Position").unwrap_or(-1)
    }
    fn player(&self) -> Proxy<'_> {
        Proxy::new(&self.0, NAME, PATH, PLAYER).unwrap()
    }
    fn call(&self, method: &str) {
        self.player().call_method(method, &()).unwrap();
    }
}

/// Plays a silent file through the real backend and controls it from another connection, as a
/// media key would. Needs a sound output, and a bus and folders of its own:
/// `dbus-run-session -- cargo test --release -- --ignored media_controls`
#[test]
#[ignore = "needs a session bus and sound"]
fn media_controls_reach_the_player() {
    let dir = std::env::temp_dir().join(format!("feather-mpris-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    // Safety: run on its own (see above), so nothing else reads the environment meanwhile.
    unsafe {
        std::env::set_var("XDG_CONFIG_HOME", &dir);
        std::env::set_var("XDG_CACHE_HOME", &dir);
    }
    let songs = vec![song(&dir, "one #1.wav"), song(&dir, "two.wav")];
    let (backend, _events) = crate::spotify::start(egui::Context::default());
    let remote = Remote(Connection::session().unwrap());

    wait("on the bus", || remote.status() == "Stopped");
    backend.send(Cmd::Play { key: "local".into(), tracks: songs, index: 0 });
    wait("playing", || remote.status() == "Playing" && remote.title() == "one #1.wav");
    wait("time passes", || remote.position() > 300_000);
    remote.call("Pause");
    wait("paused", || remote.status() == "Paused");
    remote.call("Pause");
    thread::sleep(Duration::from_millis(200));
    assert_eq!(remote.status(), "Paused", "pausing twice doesn't play");
    remote.call("PlayPause");
    wait("playing again", || remote.status() == "Playing");
    remote.player().call_method("Seek", &(30_000_000i64,)).unwrap();
    wait("seeked", || (30_000_000..40_000_000).contains(&remote.position()));
    remote.call("Next");
    wait("the next song", || remote.title() == "two.wav");
    remote.player().set_property("Volume", 0.25).unwrap();
    wait("volume", || remote.get("Volume") == Some(0.25));
    let _ = fs::remove_dir_all(&dir);
}
