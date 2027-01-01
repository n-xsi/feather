use super::{Account, DEVICE_NAME, cache_dir, data_dir, exe, log_path, process};
use anyhow::{Result, anyhow};
use futures_util::{SinkExt as _, StreamExt as _};
use serde_json::Value;
use std::{
    collections::VecDeque,
    process::Stdio,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    time::Duration,
};
use tokio::{
    fs,
    io::{AsyncBufReadExt as _, AsyncRead, AsyncWriteExt as _, BufReader},
    net::TcpStream,
    process::{Child, Command},
    sync::{
        mpsc::{UnboundedSender, unbounded_channel},
        oneshot,
    },
    time::sleep,
};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream, connect_async, tungstenite::Message};

const TAIL_LINES: usize = 12;

pub enum EngineEvent {
    Connected,
    Report(Value),
    Account(Account),
    Closed,
    /// `tail` is the last of its output.
    Exited {
        generation: u64,
        code: Option<i32>,
        tail: String,
    },
}

pub struct Engine {
    events: UnboundedSender<EngineEvent>,
    /// Counts starts
    generation: u64,
    kill: Option<oneshot::Sender<()>>,
    ws: Option<UnboundedSender<String>>,
    tail: Tail,
    /// Leaves songs out of soloist.log
    private: Arc<AtomicBool>,
}

impl Engine {
    pub fn new(events: UnboundedSender<EngineEvent>, private: bool) -> Self {
        let private = Arc::new(AtomicBool::new(private));
        Self { events, generation: 0, kill: None, ws: None, tail: Tail::default(), private }
    }

    pub fn keep_private(&self, on: bool) {
        self.private.store(on, Relaxed);
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn running(&self) -> bool {
        self.kill.is_some()
    }

    /// False if it isn't connected.
    pub(super) fn send(&self, message: Value) -> bool {
        self.ws.as_ref().is_some_and(|ws| ws.send(message.to_string()).is_ok())
    }

    pub async fn stop(&mut self) {
        self.ws = None;
        if let Some(kill) = self.kill.take() {
            let _ = kill.send(());
        }
        // it needs a moment to let go of the data dir
        sleep(Duration::from_millis(300)).await;
    }

    /// `volume` is in percent.
    pub async fn start(&mut self, cache_mb: u32, volume: u32) -> Result<()> {
        self.stop().await;
        process::kill_stale().await;
        fs::create_dir_all(data_dir()).await?;
        fs::create_dir_all(cache_dir()).await?;
        self.generation += 1;
        self.tail.clear();
        let mut child = launch(cache_mb, volume)?;
        self.keep_output(&mut child).await;
        self.watch(child);
        let port = self.port().await?;
        self.connect(port).await
    }

    /// Into soloist.log. The last lines are for error messages.
    async fn keep_output(&self, child: &mut Child) {
        let log = fs::OpenOptions::new().create(true).append(true).open(log_path()).await.ok();
        let log = Arc::new(tokio::sync::Mutex::new(log));
        let stdout = child.stdout.take().map(|p| Box::new(p) as Box<dyn AsyncRead + Unpin + Send>);
        let stderr = child.stderr.take().map(|p| Box::new(p) as Box<dyn AsyncRead + Unpin + Send>);
        for pipe in [stdout, stderr].into_iter().flatten() {
            let (tail, log, private) = (self.tail.clone(), log.clone(), self.private.clone());
            let events = self.events.clone();
            tokio::spawn(async move {
                let mut lines = BufReader::new(pipe).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    if let Some(account) = Account::from_line(&line) {
                        let _ = events.send(EngineEvent::Account(account));
                    }
                    if private.load(Relaxed) && line.contains("spotify:") {
                        continue;
                    }
                    if let Some(f) = log.lock().await.as_mut() {
                        let _ = f.write_all(format!("{line}\n").as_bytes()).await;
                    }
                    tail.push(line);
                }
            });
        }
    }

    /// Stays quiet if `stop` did it.
    fn watch(&mut self, mut child: Child) {
        let (kill, killed) = oneshot::channel();
        self.kill = Some(kill);
        let (events, tail, generation) = (self.events.clone(), self.tail.clone(), self.generation);
        tokio::spawn(async move {
            let code = tokio::select! {
                st = child.wait() => st.ok().and_then(|s| s.code()),
                _ = killed => {
                    let _ = child.kill().await;
                    return;
                }
            };
            sleep(Duration::from_millis(200)).await;
            let _ = events.send(EngineEvent::Exited { generation, code, tail: tail.text() });
        });
    }

    /// Soloist writes it to a file.
    async fn port(&self) -> Result<u16> {
        for _ in 0..100 {
            let written = fs::read_to_string(data_dir().join("ws.port")).await;
            if let Some(port) = written.ok().and_then(|s| s.trim().parse().ok()) {
                return Ok(port);
            }
            if self.kill.as_ref().is_some_and(|k| k.is_closed()) {
                break;
            }
            sleep(Duration::from_millis(150)).await;
        }
        Err(anyhow!("Soloist didn't open its control port. {}", self.tail.text()))
    }

    async fn connect(&mut self, port: u16) -> Result<()> {
        let url = format!("ws://127.0.0.1:{port}");
        let mut last = String::new();
        for _ in 0..20 {
            match connect_async(&url).await {
                Ok((stream, _)) => {
                    self.ws = Some(self.talk(stream));
                    let _ = self.events.send(EngineEvent::Connected);
                    return Ok(());
                }
                Err(e) => last = e.to_string(),
            }
            sleep(Duration::from_millis(250)).await;
        }
        Err(anyhow!("couldn't connect to Soloist: {last}"))
    }

    fn talk(&self, stream: WebSocketStream<MaybeTlsStream<TcpStream>>) -> UnboundedSender<String> {
        let (mut sink, mut incoming) = stream.split();
        let (tx, mut outgoing) = unbounded_channel::<String>();
        tokio::spawn(async move {
            while let Some(s) = outgoing.recv().await {
                if sink.send(Message::Text(s.into())).await.is_err() {
                    break;
                }
            }
        });
        let events = self.events.clone();
        tokio::spawn(async move {
            while let Some(Ok(m)) = incoming.next().await {
                let Message::Text(text) = m else { continue };
                if let Ok(v) = serde_json::from_str(&text) {
                    let _ = events.send(EngineEvent::Report(v));
                }
            }
            let _ = events.send(EngineEvent::Closed);
        });
        tx
    }
}

fn launch(cache_mb: u32, volume: u32) -> Result<Child> {
    let mut cmd = Command::new(exe());
    cmd.args(["--device-name", DEVICE_NAME, "--ws", "127.0.0.1:0"])
        .arg("--data-dir")
        .arg(data_dir())
        .arg("--cache-dir")
        .arg(cache_dir())
        .args(["--cache-size", &cache_mb.max(100).to_string()])
        .args(["--initial-volume", &volume.min(100).to_string()])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    process::spawn(&mut cmd).map_err(|e| anyhow!("couldn't start Soloist: {e}"))
}

#[derive(Clone, Default)]
struct Tail(Arc<Mutex<VecDeque<String>>>);

impl Tail {
    fn clear(&self) {
        self.0.lock().unwrap().clear();
    }

    fn push(&self, line: String) {
        let mut lines = self.0.lock().unwrap();
        lines.push_back(line);
        while lines.len() > TAIL_LINES {
            lines.pop_front();
        }
    }

    fn text(&self) -> String {
        self.0.lock().unwrap().iter().cloned().collect::<Vec<_>>().join("\n")
    }
}
