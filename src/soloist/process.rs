//! Soloist as a process of this PC: hidden, and never outliving Feather.

use super::data_dir;
use std::{io, time::Duration};
use tokio::{
    fs,
    process::{Child, Command},
};

/// Keep a console window from flashing up on Windows.
pub fn hidden(cmd: &mut Command) -> &mut Command {
    #[cfg(windows)]
    cmd.creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW);
    cmd
}

/// Start Soloist so that it ends with Feather, even if that crashes.
pub fn spawn(cmd: &mut Command) -> io::Result<Child> {
    #[cfg(target_os = "linux")]
    bind_to_app_on_spawn(cmd);
    let child = hidden(cmd).kill_on_drop(true).spawn()?;
    #[cfg(windows)]
    bind_to_app(&child);
    Ok(child)
}

/// A job object that kills everything in it when Feather exits (even on a crash), so Soloist
/// never keeps playing after the window is gone.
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

/// Linux: have the kernel stop Soloist when Feather exits (even on a crash).
#[cfg(target_os = "linux")]
fn bind_to_app_on_spawn(cmd: &mut Command) {
    // Safety: prctl is async-signal-safe, as pre_exec requires.
    unsafe {
        cmd.pre_exec(|| {
            libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM);
            Ok(())
        });
    }
}

/// Kill a Soloist left behind by a previous run of Feather (it would hold the data dir lock).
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

/// Stop process `pid` if it's a Soloist; true if it was.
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
    let name = fs::read_to_string(format!("/proc/{pid}/comm")).await.unwrap_or_default();
    if !name.trim().starts_with("soloist") {
        return false;
    }
    // Safety: plain kill(2) on a process we've just identified.
    unsafe { libc::kill(pid as i32, libc::SIGKILL) };
    true
}
