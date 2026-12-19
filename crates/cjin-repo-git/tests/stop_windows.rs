// codechi:test zit
#![cfg(windows)]

use cjin_repo_git::git_lines;
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

fn alive(pid: u32) -> bool {
    let output = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"])
        .output()
        .unwrap();
    assert!(output.status.success(), "tasklist failed for {pid}");
    String::from_utf8_lossy(&output.stdout).contains(&format!("\"{pid}\""))
}

fn write_orphan_script(dir: &Path) {
    let pid = dir.join("pid").to_string_lossy().replace('\'', "''");
    let ready = dir.join("ready").to_string_lossy().replace('\'', "''");
    let grandchild = format!(
        "$p = Start-Process -PassThru -WindowStyle Hidden -FilePath ping -ArgumentList '-n','120','127.0.0.1'; \
         Set-Content -LiteralPath '{pid}.tmp' -Value $p.Id; \
         Move-Item -LiteralPath '{pid}.tmp' -Destination '{pid}'"
    ).replace('\'', "''");
    let script = format!(
        "$encoded = [Convert]::ToBase64String([Text.Encoding]::Unicode.GetBytes('{grandchild}')); \
         $i = Start-Process -PassThru -WindowStyle Hidden -FilePath powershell -ArgumentList '-NoProfile','-NonInteractive','-EncodedCommand',$encoded; \
         $i.WaitForExit(); \
         Set-Content -LiteralPath '{ready}.tmp' -Value 'ready'; \
         Move-Item -LiteralPath '{ready}.tmp' -Destination '{ready}'; Start-Sleep 120"
    );
    std::fs::write(dir.join("orphan.ps1"), script).unwrap();
}

#[test]
fn stop_ends_git_call_and_its_orphaned_grandchild() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    git_lines(top, &["init", "-q"]).unwrap();
    write_orphan_script(top);
    let at = top.to_path_buf();
    let call = std::thread::spawn(move || {
        git_lines(&at, &["-c", "alias.slow=!powershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -File orphan.ps1", "slow"])
    });

    let deadline = Instant::now() + Duration::from_secs(20);
    while !(top.join("ready").exists() && top.join("pid").exists()) && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(50));
    }
    let ready = top.join("ready").exists();
    let pid = std::fs::read_to_string(top.join("pid")).ok().and_then(|s| s.trim().parse::<u32>().ok());
    let was_alive = pid.is_some_and(alive);
    cjin_runner::request_stop();
    let answer = call.join().unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let mut still_alive = pid.is_some_and(alive);
    while still_alive && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
        still_alive = pid.is_some_and(alive);
    }
    if let Some(pid) = pid.filter(|_| still_alive) {
        let _ = Command::new("taskkill").args(["/F", "/PID", &pid.to_string()]).output();
    }
    assert!(ready && pid.is_some(), "the intermediate did not exit and publish the ping pid");
    assert!(was_alive, "the orphaned ping was not alive before the stop");
    assert!(answer.as_ref().is_err_and(|e| e.contains("because Jin was told to stop")), "{answer:?}");
    assert!(!still_alive, "orphaned ping {pid:?} outlived the stopped git call");
}
