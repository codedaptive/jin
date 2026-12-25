// codechi:test zit
#![cfg(windows)]

mod common;

use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

fn alive(pid: u32) -> bool {
    let output = Command::new("tasklist").args(["/FI", &format!("PID eq {pid}"), "/NH", "/FO", "CSV"]).output().unwrap();
    assert!(output.status.success());
    String::from_utf8_lossy(&output.stdout).contains(&format!("\"{pid}\""))
}

struct Cleanup(PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        if let Ok(pid) = std::fs::read_to_string(self.0.join("holderpid")) {
            let _ = Command::new("taskkill").args(["/F", "/PID", pid.trim()]).output();
        }
    }
}

#[test]
fn a_stop_leaves_an_exited_sync_alone_and_does_not_count_it_on_windows() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let _cleanup = Cleanup(top.to_path_buf());
    let script = top.join("ccting.cmd");
    std::fs::write(top.join("ready.json"), common::ready_status(top)).unwrap();
    std::fs::write(&script, "@echo off\r\npowershell -NoProfile -NonInteractive -ExecutionPolicy Bypass -File \"%~dp0ting.ps1\" %*\r\nexit /b %errorlevel%\r\n").unwrap();
    std::fs::write(top.join("ting.ps1"), r#"
$dir = $PSScriptRoot
if ($args[0] -eq 'status') { [Console]::Out.Write((Get-Content -Raw -Encoding UTF8 -LiteralPath "$dir\ready.json")); exit 0 }
if ($args[0] -eq 'sync') {
    try { New-Item -ItemType Directory -Path "$dir\sync-lock" -ErrorAction Stop | Out-Null } catch { exit 0 }
    $parent = (Get-CimInstance Win32_Process -Filter "ProcessId=$PID").ParentProcessId
    Set-Content -LiteralPath "$dir\syncpid" -Value $parent
    $p = Start-Process -PassThru -WindowStyle Hidden -FilePath ping -ArgumentList '-n','120','127.0.0.1' -RedirectStandardOutput "$dir\holder.out" -RedirectStandardError "$dir\holder.err"
    Set-Content -LiteralPath "$dir\holderpid.tmp" -Value $p.Id
    Move-Item -LiteralPath "$dir\holderpid.tmp" -Destination "$dir\holderpid"
    exit 0
}
if ($args[0] -ne 'checkpoint' -or $args[1] -ne '--json') { exit 9 }
if (Test-Path -LiteralPath "$dir\holderpid") {
    New-Item -ItemType File -Path "$dir\asking" -Force | Out-Null
    Start-Sleep 120
    exit 0
}
Write-Output '{"pending":1,"fresh":false}'
exit 3
"#).unwrap();
    let at = top.to_path_buf();
    let stopper = std::thread::spawn(move || {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            if let (Ok(sync), Ok(holder)) = (
                std::fs::read_to_string(at.join("syncpid")),
                std::fs::read_to_string(at.join("holderpid")),
            ) {
                let sync: u32 = sync.trim().parse().unwrap();
                let holder: u32 = holder.trim().parse().unwrap();
                if !alive(sync) && at.join("asking").exists() {
                    assert!(alive(holder), "holder was not alive before the stop");
                    let before = cjin_runner::runs_ended();
                    cjin_runner::request_stop();
                    return (holder, before);
                }
            }
            assert!(Instant::now() < deadline, "sync did not exit while checkpoint was in flight");
            std::thread::sleep(Duration::from_millis(20));
        }
    });
    let answer = CliTing::new(&script, top).with_catch_up(Duration::from_secs(20)).check_fresh(Instant::now() + Duration::from_secs(300), &std::collections::BTreeSet::new());
    let (holder, before) = stopper.join().unwrap();
    assert!(answer.as_ref().is_err_and(|error| error.to_string().contains("because Jin was told to stop")), "{answer:?}");
    assert!(alive(holder), "holder {holder} was ended with an already exited sync");
    assert_eq!(cjin_runner::runs_ended(), before + 1);
}
