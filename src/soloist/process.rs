use super::data_dir;
use std::{io, time::Duration};
use tokio::{
    fs,
    process::{Child, Command},
};

/// No console window
pub fn hidden(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    cmd.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
    cmd
}

/// Stops with Feather, even if that crashes.
pub fn spawn(cmd: &mut Command) -> io::Result<Child> {
    #[cfg(target_os = "linux")]
    bind_to_app_on_spawn(cmd);
    let child = hidden(cmd).kill_on_drop(true).spawn()?;
    #[cfg(any(windows, target_os = "macos"))]
    bind_to_app(&child);
    Ok(child)
}

/// Windows kills what's in the job when we exit.
#[cfg(windows)]
fn bind_to_app(child: &Child) {
    use std::sync::OnceLock;
    use windows_sys::Win32::System::JobObjects::*;
    static JOB: OnceLock<usize> = OnceLock::new();
    let job = *JOB.get_or_init(|| unsafe {
        let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if job.is_null() {
            return 0;
        }
        let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(
            job,
            JobObjectExtendedLimitInformation,
            &info as *const _ as *const _,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        );
        job as usize
    });
    if job != 0
        && let Some(h) = child.raw_handle()
    {
        unsafe {
            AssignProcessToJobObject(job as _, h as _);
        }
    }
}

/// The kernel kills it when we exit.
#[cfg(target_os = "linux")]
fn bind_to_app_on_spawn(cmd: &mut Command) {
    // SAFETY: prctl is async-signal-safe, as pre_exec requires
    unsafe {
        cmd.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            Ok(())
        });
    }
}

/// macOS has nothing for this. A shell script gets the pid through a pipe and kills it when the
/// pipe closes.
#[cfg(target_os = "macos")]
fn bind_to_app(child: &Child) {
    use std::{
        io::Write as _,
        process::{ChildStdin, Command, Stdio},
        sync::{LazyLock, Mutex},
    };
    /// The pid may be something else's by then, so it checks the name.
    const WATCH: &str = r#"while read -r p; do last=$p; done
case "$(ps -o comm= -p "$last")" in */soloist) kill "$last";; esac"#;
    static WATCHER: LazyLock<Mutex<Option<ChildStdin>>> = LazyLock::new(|| {
        let mut sh = Command::new("/bin/sh");
        sh.args(["-c", WATCH]).stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null());
        // or Ctrl+C in a terminal stops this too
        std::os::unix::process::CommandExt::process_group(&mut sh, 0);
        let started = sh.spawn().inspect_err(|e| log::warn!("nothing will stop Soloist after a crash: {e}"));
        Mutex::new(started.ok().and_then(|mut sh| sh.stdin.take()))
    });
    if let (Some(pid), Some(pipe)) = (child.id(), WATCHER.lock().unwrap().as_mut()) {
        let _ = writeln!(pipe, "{pid}");
    }
}

/// One left from a crash still has the data dir locked.
pub async fn kill_stale() {
    if let Ok(s) = fs::read_to_string(data_dir().join("soloist.pid")).await
        && let Ok(pid) = s.trim().parse::<u32>()
        && kill_if_soloist(pid).await
    {
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
    let _ = fs::remove_file(data_dir().join("ws.port")).await;
    let _ = fs::remove_file(data_dir().join("ws.addr")).await;
}

#[cfg(windows)]
async fn kill_if_soloist(pid: u32) -> bool {
    let filter = format!("PID eq {pid}");
    let out = hidden(Command::new("tasklist").args(["/FI", &filter, "/FO", "CSV", "/NH"])).output().await;
    if !out.is_ok_and(|o| String::from_utf8_lossy(&o.stdout).to_lowercase().contains("soloist")) {
        return false;
    }
    let _ = hidden(Command::new("taskkill").args(["/PID", &pid.to_string(), "/F"])).status().await;
    true
}

#[cfg(not(windows))]
async fn kill_if_soloist(pid: u32) -> bool {
    if !process_name(pid).await.starts_with("soloist") {
        return false;
    }
    // SAFETY: plain kill(2) on a process we just checked
    unsafe { libc::kill(pid as i32, libc::SIGKILL) };
    true
}

#[cfg(target_os = "linux")]
async fn process_name(pid: u32) -> String {
    fs::read_to_string(format!("/proc/{pid}/comm")).await.unwrap_or_default()
}

#[cfg(target_os = "macos")]
async fn process_name(pid: u32) -> String {
    let out = Command::new("ps").args(["-o", "comm=", "-p", &pid.to_string()]).output().await;
    let path = out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_owned()).unwrap_or_default();
    path.rsplit('/').next().unwrap_or_default().to_owned()
}
