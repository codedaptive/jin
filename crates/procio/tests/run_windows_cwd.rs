// codechi:test zit
#![cfg(windows)]

mod common;

use common::TempDir;
use procio::{run, Cmd};
use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn relative_program_runs_from_the_cmd_cwd() {
    let dir = TempDir::new();
    fs::create_dir(dir.path("sub")).unwrap();
    fs::write(dir.path("sub").join("tool.cmd"), "@echo from-cwd\r\n").unwrap();
    fs::write(dir.path("tool.cmd"), "@echo from-dot\r\n").unwrap();
    for (program, expected) in [("sub\\tool", "from-cwd"), (".\\tool.cmd", "from-dot")] {
        let cmd = Cmd { cwd: Some(dir.0.clone()), ..Cmd::new(program) };
        let output = run(&cmd).unwrap();
        assert_eq!(output.code, Some(0), "{program}");
        assert!(String::from_utf8_lossy(&output.stdout).contains(expected), "{program}");
    }
}

struct TargetDir(PathBuf);

impl Drop for TargetDir {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn relative_program_with_a_relative_cwd_runs_once_joined() {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"));
    fs::create_dir_all(&root).unwrap();
    let name = format!("procio-cwd-{}-{}", std::process::id(),
        SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos());
    let dir = TargetDir(root.join(name));
    fs::create_dir(&dir.0).unwrap();
    fs::create_dir(dir.0.join("sub")).unwrap();
    fs::write(dir.0.join("sub").join("tool.cmd"), "@echo from-cwd\r\n").unwrap();

    let current = std::env::current_dir().unwrap();
    let common = current.components().zip(dir.0.components()).take_while(|(a, b)| a == b).count();
    assert!(common > 0, "target and current directory must share a drive");
    let mut cwd = PathBuf::new();
    for _ in current.components().skip(common) {
        cwd.push("..");
    }
    for component in dir.0.components().skip(common) {
        cwd.push(component.as_os_str());
    }
    let output = run(&Cmd { cwd: Some(cwd), ..Cmd::new("sub\\tool") }).unwrap();
    assert_eq!(output.code, Some(0));
    assert!(String::from_utf8_lossy(&output.stdout).contains("from-cwd"));
}
