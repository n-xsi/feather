//! Playing music files.

use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, cpal::BufferSize};
use std::{
    fs::File,
    path::{Path, PathBuf},
    sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel},
    time::Duration,
};

pub enum PlayerCmd {
    /// Play a file; the number tags the "ended" report.
    Load(PathBuf, u64),
    Pause,
    Resume,
    Seek(u64),
    Volume(f32),
    Stop,
}

/// Plays one file at a time on its own thread.
pub struct Player {
    tx: Sender<PlayerCmd>,
}

impl Player {
    /// `ended(n, error)` is called when the file started by `Load(.., n)` finishes or can't be
    /// played.
    pub fn start(ended: impl Fn(u64, Option<String>) + Send + 'static) -> Self {
        let (tx, rx) = channel();
        let deck = move || Deck { ended, output: None, song: None, run: 0, live: false, volume: 0.6 }.work(rx);
        std::thread::Builder::new().name("local-audio".into()).spawn(deck).expect("spawn local audio thread");
        Player { tx }
    }

    pub fn send(&self, c: PlayerCmd) {
        let _ = self.tx.send(c);
    }
}

/// The audio thread's side of it.
struct Deck<F> {
    ended: F,
    /// Opened on first use, so Spotify-only sessions never touch the output device.
    output: Option<MixerDeviceSink>,
    song: Option<rodio::Player>,
    /// The number `song` was loaded with, and whether its end is still to be reported.
    run: u64,
    live: bool,
    volume: f32,
}

impl<F: Fn(u64, Option<String>)> Deck<F> {
    fn work(mut self, commands: Receiver<PlayerCmd>) {
        loop {
            match commands.recv_timeout(Duration::from_millis(200)) {
                Ok(c) => self.handle(c),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => break,
            }
            if self.live && self.song.as_ref().is_some_and(|s| s.empty()) {
                self.live = false;
                (self.ended)(self.run, None);
            }
        }
    }

    fn handle(&mut self, c: PlayerCmd) {
        match (c, &self.song) {
            (PlayerCmd::Load(path, run), _) => {
                self.stop();
                self.run = run;
                if let Err(e) = self.load(&path) {
                    (self.ended)(run, Some(e));
                }
            }
            (PlayerCmd::Stop, _) => self.stop(),
            (PlayerCmd::Volume(v), song) => {
                if let Some(s) = song {
                    s.set_volume(gain(v));
                }
                self.volume = v;
            }
            (PlayerCmd::Pause, Some(s)) => s.pause(),
            (PlayerCmd::Resume, Some(s)) => s.play(),
            (PlayerCmd::Seek(ms), Some(s)) => {
                if let Err(e) = s.try_seek(Duration::from_millis(ms)) {
                    log::warn!("local seek: {e}");
                }
            }
            _ => {}
        }
    }

    fn stop(&mut self) {
        self.live = false;
        if let Some(s) = self.song.take() {
            s.stop();
        }
    }

    fn load(&mut self, path: &Path) -> Result<(), String> {
        let output = match &mut self.output {
            Some(o) => o,
            none => none.insert(open_output()?),
        };
        let file = File::open(path).map_err(|e| e.to_string())?;
        let decoder = Decoder::try_from(file).map_err(|e| e.to_string())?;
        let song = rodio::Player::connect_new(output.mixer());
        song.set_volume(gain(self.volume));
        song.append(decoder);
        self.song = Some(song);
        self.live = true;
        Ok(())
    }
}

fn open_output() -> Result<MixerDeviceSink, String> {
    // AirPods don't allow buffers as big as rodio's, so if that fails, the device picks the size.
    let mut sink = DeviceSinkBuilder::open_default_sink()
        .or_else(|_| DeviceSinkBuilder::from_default_device()?.with_buffer_size(BufferSize::Default).open_stream())
        .map_err(|e| format!("no audio output: {e}"))?;
    sink.log_on_drop(false);
    Ok(sink)
}

/// Slider position to loudness: a squared curve sounds even across the range.
fn gain(v: f32) -> f32 {
    let v = v.clamp(0.0, 1.0);
    v * v
}
