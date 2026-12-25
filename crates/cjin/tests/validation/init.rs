// codechi:test validation
use crate::scratch_ting::ScratchTing;
use crate::write::write;
use std::path::Path;
use std::process::Output;

#[path = "../support/commit_all.rs"]
mod commit_all;
#[path = "../support/init_command.rs"]
mod init_command;

use commit_all::commit_all;
use init_command::init_command;

fn init(top: &Path, ting: &ScratchTing) -> Output {
    init_command(top, ting).output().unwrap()
}

#[cfg(unix)]
#[test]
fn init_stops_with_exit_1_when_cargo_cannot_list_a_root() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path();
    let ting = ScratchTing::new();
    write(top, "Cargo.toml", "[package]\nname = \"broken\"\nversion = \"0.1.0\"\nedition = \"2021\"\n[dependencies\n");
    write(top, ".gitignore", ".ccting/\ntarget/\n");
    commit_all(top);
    let indexed = ting.ting().arg("init").arg(top).output().unwrap();
    assert!(indexed.status.success(), "{indexed:?}");
    let out = init(top, &ting);
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    assert_eq!(out.status.code(), Some(1), "{text}");
    assert!(text.contains("cargo metadata") && text.contains("failed"), "{text}");
    assert!(!text.contains("4:1:") && !text.lines().any(|line| line.starts_with("tool fault:")), "{text}");
    assert!(!top.join("jin.toml").exists(), "{text}");
}
