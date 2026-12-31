// codechi:test zit
#![cfg(windows)]

use cjin_ting::{NotReady, Ting, TingError};
use cjin_ting_cli::CliTing;
use std::process::Command;

#[test]
fn reach_reports_whether_ting_read_all_input() {
    let files: Vec<String> = (0..5000).map(|n| format!("src/{n:040x}.rs")).collect();
    for (label, body, count, expected) in [
        ("writer running", "start \"\" /b powershell -NoProfile -NonInteractive -Command \"$PID | Set-Content '%~dp0pid'; Start-Sleep 60\" >nul 2>nul\r\npowershell -NoProfile -NonInteractive -Command \"while (-not (Test-Path '%~dp0pid')) { Start-Sleep -Milliseconds 20 }\"\r\n", 5000, true),
        ("all read", "powershell -NoProfile -NonInteractive -Command \"$null = [Console]::In.ReadToEnd()\"\r\n", 3, false),
        ("writer failed", "", 5000, true),
    ] {
        let dir = tempfile::tempdir().unwrap();
        let program = dir.path().join("ccting.cmd");
        std::fs::write(&program, format!("@echo off\r\n{body}echo {{\"affectedTests\":[],\"completeness\":{{\"complete\":true,\"reasons\":[]}}}}\r\nexit /b 0\r\n")).unwrap();
        let result = CliTing::new(program, dir.path()).reach(&files[..count]);
        if label == "writer running" {
            let pid = std::fs::read_to_string(dir.path().join("pid")).unwrap();
            let _ = Command::new("taskkill").args(["/F", "/PID", pid.trim()]).output();
        }
        if expected {
            assert_eq!(result, Err(TingError::NotReady(NotReady::Failed("ccting ended without reading all the files it was given".into()))), "{label}");
        } else {
            assert!(result.is_ok(), "{label}: {result:?}");
        }
    }
}
