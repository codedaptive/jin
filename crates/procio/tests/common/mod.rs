// The integration tests' shared helpers, kept together in one module: test support, not product code.
#![allow(dead_code)] // Each test target uses only part of this shared helper.

use procio::Cmd;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

pub struct TempDir(pub PathBuf);

impl TempDir {
    pub fn new() -> Self {
        let name = format!(
            "jin-procio-{}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).unwrap();
        Self(path)
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }

    pub fn canonical(&self) -> PathBuf {
        use read_regular::PathKind;
        plain_path::canonical(&self.0, |e| PathKind::from(e) == PathKind::Absent).unwrap()
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        #[cfg(unix)]
        fs::remove_dir_all(&self.0).unwrap();
        #[cfg(windows)]
        for attempt in 0..50 {
            match fs::remove_dir_all(&self.0) {
                Ok(()) => return,
                // A second panic while a failed test unwinds would abort the binary and hide the other results.
                Err(error) if attempt == 49 && std::thread::panicking() => {
                    eprintln!("left behind {}: {error}", self.0.display());
                    return;
                }
                Err(error) if attempt == 49 => panic!("removing {}: {error}", self.0.display()),
                Err(_) => std::thread::sleep(std::time::Duration::from_millis(100)),
            }
        }
    }
}

pub fn shell(unix: &str, windows: &str) -> Cmd {
    let (program, flag, script) = if cfg!(windows) { ("cmd", "/c", windows) } else { ("sh", "-c", unix) };
    Cmd { args: vec![flag.into(), script.into()], ..Cmd::new(program) }
}

pub fn batch(dir: &TempDir, name: &str, lines: &[&str]) -> Cmd {
    let path = dir.path(&format!("{name}.cmd"));
    fs::write(&path, format!("@echo off\r\n{}\r\n", lines.join("\r\n"))).unwrap();
    Cmd::new(path)
}

// Normalize CRLF on Windows; preserve text unchanged elsewhere.
pub fn unix_text(s: &str) -> String {
    #[cfg(windows)]
    { s.replace("\r\n", "\n") }
    #[cfg(not(windows))]
    { s.to_owned() }
}
