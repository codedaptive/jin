// codechi:test zit
#![cfg(windows)]

mod common;

use common::TempDir;
use procio::{run, Cmd, ProcError};
use std::fs;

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
