#![cfg(unix)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

#[allow(dead_code)]
pub type Read = (&'static str, fn(&Path) -> Result<(), cjin_runner::RunFault>);

pub fn alive(pid: &str) -> bool {
    std::process::Command::new("kill").args(["-0", pid]).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}

pub struct Holder(pub PathBuf);

impl Drop for Holder {
    fn drop(&mut self) {
        if let Ok(pid) = std::fs::read_to_string(&self.0) {
            let pid = pid.trim();
            let _ = std::process::Command::new("kill").arg(pid).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status();
            let end = Instant::now() + Duration::from_secs(20);
            while alive(pid) && Instant::now() < end {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }
}
