#![allow(dead_code)]
#![cfg(unix)]

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

pub fn scripted_ting(dir: &Path, body: &str) -> cjin_ting_cli::CliTing {
    let script = dir.join("ccting");
    std::fs::write(&script, format!("#!/bin/sh\nDIR={dir:?}\n{body}\n")).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
    cjin_ting_cli::CliTing::new(script, dir)
}

pub fn settled(dir: &Path) {
    let stand_in = dir.join("ccting");
    let end = Instant::now() + Duration::from_secs(20);
    while std::process::Command::new("pgrep").arg("-f").arg(&stand_in).stdout(Stdio::null()).status().unwrap().success() {
        assert!(Instant::now() < end, "stand-in {} still running after 20 s", stand_in.display());
        std::thread::sleep(Duration::from_millis(10));
    }
}

pub fn script(dir: &Path, body: &str) -> std::path::PathBuf {
    let path = dir.join("ccting");
    std::fs::write(&path, format!("#!/bin/sh\n{body}\n")).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

pub fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}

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

pub struct Holder(pub String);

impl Drop for Holder {
    fn drop(&mut self) {
        let _ = std::process::Command::new("kill").arg(&self.0).stdout(Stdio::null()).stderr(Stdio::null()).status();
        let end = Instant::now() + Duration::from_secs(20);
        while alive(&self.0) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

pub fn stop_once_written(pid_file: PathBuf) -> std::thread::JoinHandle<String> {
    std::thread::spawn(move || {
        let end = Instant::now() + Duration::from_secs(20);
        while !pid_file.exists() {
            assert!(Instant::now() < end, "the holder pid was not written");
            std::thread::sleep(Duration::from_millis(20));
        }
        std::thread::sleep(Duration::from_millis(300));
        cjin_runner::request_stop();
        std::fs::read_to_string(pid_file).unwrap().trim().to_string()
    })
}
