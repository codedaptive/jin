#![allow(dead_code)]

#[cfg(unix)]
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
#[cfg(unix)]
use std::path::PathBuf;
#[cfg(unix)]
use std::process::Stdio;
#[cfg(windows)]
use std::process::Command;
use std::time::{Duration, Instant};

pub const BOUND: &str = "the call's --within bound passed; the same command asks again";
pub const WAIT_TOLD: &str = "the wait for Ting was ended because Jin was told to stop; the same command asks again";

#[cfg(unix)]
pub fn scripted_ting(dir: &Path, body: &str) -> cjin_ting_cli::CliTing {
    let script = dir.join("ccting");
    std::fs::write(&script, format!("#!/bin/sh\nDIR={dir:?}\n{body}\n")).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    cjin_ting_cli::CliTing::new(script, dir)
}

#[cfg(unix)]
pub fn settled(dir: &Path) {
    let stand_in = dir.join("ccting");
    let end = Instant::now() + Duration::from_secs(20);
    while std::process::Command::new("pgrep").arg("-f").arg(&stand_in).stdout(Stdio::null()).status().unwrap().success() {
        assert!(Instant::now() < end, "stand-in {} still running after 20 s", stand_in.display());
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(windows)]
pub fn scripted_ting(dir: &Path, body: &str) -> cjin_ting_cli::CliTing {
    let script = dir.join("ccting.cmd");
    std::fs::write(&script, "@echo off\r\npowershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -File \"%~dp0ting.ps1\" %*\r\nexit /b %errorlevel%\r\n").unwrap();
    let literal = dir.to_str().unwrap().replace('\'', "''");
    std::fs::write(dir.join("ting.ps1"), format!("\u{feff}$DIR = '{literal}'\r\n{body}\r\n")).unwrap();
    cjin_ting_cli::CliTing::new(script, dir)
}

#[cfg(windows)]
pub fn settled(dir: &Path) {
    let stand_in = dir.join("ccting.cmd");
    let end = Instant::now() + Duration::from_secs(20);
    loop {
        let output = Command::new("powershell")
            .env("STAND_IN", &stand_in)
            .args(["-NoProfile", "-NonInteractive", "-Command", r#"
Get-CimInstance Win32_Process -ErrorAction Stop | Where-Object {
    $_.ProcessId -ne $PID -and $_.CommandLine -and $_.CommandLine.Contains($env:STAND_IN)
} | Select-Object -ExpandProperty ProcessId
"#]).output().unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        if output.stdout.is_empty() {
            return;
        }
        assert!(Instant::now() < end, "stand-in {} still running after 20 s", stand_in.display());
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[cfg(windows)]
pub fn alive(pid: u32) -> bool {
    let output = Command::new("tasklist").args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"]).output().unwrap();
    assert!(output.status.success());
    String::from_utf8_lossy(&output.stdout).contains(&format!("\"{pid}\""))
}

#[cfg(unix)]
pub fn script(dir: &Path, body: &str) -> std::path::PathBuf {
    let path = dir.join("ccting");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[cfg(unix)]
pub fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}

#[cfg(unix)]
pub fn gone(pid: &str) -> bool {
    (0..250).any(|_| {
        let ended = !alive(pid);
        if !ended {
            std::thread::sleep(Duration::from_millis(20));
        }
        ended
    })
}

pub fn wait_for_file(path: &Path) -> bool {
    (0..1000).any(|_| {
        let there = path.is_file();
        if !there {
            std::thread::sleep(Duration::from_millis(20));
        }
        there
    })
}

#[cfg(unix)]
pub struct Holder(pub String);

#[cfg(unix)]
impl Drop for Holder {
    fn drop(&mut self) {
        let _ = std::process::Command::new("kill").arg(&self.0).stdout(Stdio::null()).stderr(Stdio::null()).status();
        let end = Instant::now() + Duration::from_secs(20);
        while alive(&self.0) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

pub fn status_for_top(text: &str, top: &Path) -> String {
    let mut answer: serde_json::Value = serde_json::from_str(text).unwrap();
    if answer["initialized"] == true {
        answer["projectPath"] = serde_json::json!(top);
    }
    if !answer["indexBuild"].is_null() {
        answer["root"] = serde_json::json!(top);
    }
    answer.to_string()
}

pub fn ready_status(top: &Path) -> String {
    format!(r#"{{"initialized":true,"projectPath":{},"version":"1.1.6","pendingChanges":{{"added":0,"modified":0,"removed":0}},"rebuildInProgress":false,"index":{{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}},"layerBuild":{{"state":"built"}}}}"#, serde_json::to_string(top).unwrap())
}

#[cfg(unix)]
pub fn stop_once_reaped(script_pid_file: PathBuf, holder_pid_file: PathBuf) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        assert!(wait_for_file(&script_pid_file), "the script pid was not written");
        let holder = Holder(std::fs::read_to_string(holder_pid_file).unwrap().trim().to_string());
        let pid = std::fs::read_to_string(script_pid_file).unwrap().trim().to_string();
        let end = Instant::now() + Duration::from_secs(20);
        while alive(&pid) {
            assert!(Instant::now() < end, "the script was not reaped");
            std::thread::sleep(Duration::from_millis(10));
        }
        assert!(alive(&holder.0), "the pipe holder exited before the stop");
        cjin_runner::request_stop();
        let pid = holder.0.clone();
        std::mem::forget(holder);
        pid
    })
}
