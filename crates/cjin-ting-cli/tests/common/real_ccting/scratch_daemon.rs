#![cfg(unix)]
use std::{path::PathBuf, process::{Command, Stdio}};

pub struct ScratchDaemon(pub PathBuf);

impl Drop for ScratchDaemon {
    fn drop(&mut self) {
        let _ = Command::new(&self.0)
            .args(["daemon", "--stop"])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}
