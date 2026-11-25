#![cfg(windows)]

use procio::{run, Cmd, ProcError};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

static NEXT_DIR: AtomicU64 = AtomicU64::new(0);

struct TempDir(PathBuf);

impl TempDir {
    fn new() -> Self {
        let name = format!(
            "tensile-procio-{}-{}-{}",
            std::process::id(),
            SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos(),
            NEXT_DIR.fetch_add(1, Ordering::Relaxed)
        );
        let path = std::env::temp_dir().join(name);
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

fn command(program: &str, dir: &TempDir) -> Cmd {
    let mut cmd = Cmd::new(program);
    cmd.env.push(("PATH".into(), dir.0.clone().into_os_string()));
    cmd
}

#[test]
fn bare_name_resolves_cmd_on_command_path() {
    let dir = TempDir::new();
    fs::write(dir.0.join("prog.cmd"), "@echo hi\r\n").unwrap();
    let output = run(&command("prog", &dir)).unwrap();
    assert_eq!(output.code, Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).contains("hi"));
}

#[test]
fn missing_on_command_path_is_not_found() {
    let dir = TempDir::new();
    assert!(matches!(run(&command("prog", &dir)), Err(ProcError::NotFound { .. })));
}

#[test]
fn batch_file_receives_argument() {
    let dir = TempDir::new();
    fs::write(dir.0.join("prog2.cmd"), "@echo %1\r\n").unwrap();
    let mut cmd = command("prog2", &dir);
    cmd.args.push("hello".into());
    let output = run(&cmd).unwrap();
    assert_eq!(output.code, Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).contains("hello"));
}
