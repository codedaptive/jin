// codechi:test zit
#![cfg(windows)]

mod common;

use common::alive;
use cjin_ting::Ting;
use cjin_ting_cli::CliTing;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

struct Cleanup(PathBuf);

impl Drop for Cleanup {
    fn drop(&mut self) {
        for name in ["syncpid", "grandchildpid"] {
            if let Ok(pid) = std::fs::read_to_string(self.0.join(name)) {
                let _ = Command::new("taskkill").args(["/F", "/PID", pid.trim()]).output();
            }
        }
    }
}

fn pid(dir: &Path, name: &str) -> u32 {
    std::fs::read_to_string(dir.join(name)).unwrap().trim().parse().unwrap()
}

#[test]
fn a_stop_ends_a_running_background_sync_and_counts_it_once_on_windows() {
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
    $p = Start-Process -PassThru -WindowStyle Hidden -FilePath ping -ArgumentList '-n','120','127.0.0.1'
    Set-Content -LiteralPath "$dir\grandchildpid.tmp" -Value $p.Id
    Move-Item -LiteralPath "$dir\grandchildpid.tmp" -Destination "$dir\grandchildpid"
    $p.WaitForExit()
    exit 0
}
if ($args[0] -ne 'checkpoint' -or $args[1] -ne '--json') { exit 9 }
if (Test-Path -LiteralPath "$dir\grandchildpid") { Write-Output '{"pending":0,"fresh":true}'; exit 0 }
Write-Output '{"pending":1,"fresh":false}'
exit 3
"#).unwrap();
    let ting = CliTing::new(&script, top).with_catch_up(Duration::from_secs(20));
    ting.check_fresh(std::time::Instant::now() + Duration::from_secs(300), &std::collections::BTreeSet::new()).unwrap();
    let sync = pid(top, "syncpid");
    let grandchild = pid(top, "grandchildpid");
    assert!(alive(sync), "sync {sync} was not alive before the stop");
    assert!(alive(grandchild), "grandchild {grandchild} was not alive before the stop");
    let before = cjin_runner::runs_ended();
    cjin_runner::request_stop();
    drop(ting);
    assert!(!alive(sync), "sync {sync} was still alive after the stop");
    assert!(!alive(grandchild), "grandchild {grandchild} was still alive after the stop");
    assert_eq!(cjin_runner::runs_ended(), before + 1);
}
