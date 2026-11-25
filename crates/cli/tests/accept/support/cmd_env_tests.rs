use std::env;
use std::path::Path;
use std::process::Command;

use super::{cmd_env, World};

/// A program that prints its environment as NAME=value lines: env on unix; on Windows, which has no env program,
/// cmd's `set`.
#[cfg(not(windows))]
fn print_env() -> Command {
    Command::new("env")
}

#[cfg(windows)]
fn print_env() -> Command {
    let mut cmd = Command::new("cmd");
    cmd.args(["/C", "set"]);
    cmd
}

#[test]
#[ignore = "acceptance: make accept"]
fn a_child_sees_the_worlds_homes_offline_cargo_and_no_caller_variable() {
    let w = World::new();
    let mut cmd = print_env();
    cmd.env("CODETEAM_ACCEPT_PROBE", "1").env("CARGO_TARGET_DIR", "/nowhere").env("CARGO_HOME", "/nowhere");
    cmd_env(&w, &mut cmd);
    let out = cmd.output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = text.lines().collect();
    // The world's bin and then the platform's PATH separator (':' on unix, ';' on Windows).
    let bin_first = env::join_paths([w.bin.as_path(), Path::new("")]).unwrap();

    assert!(lines.contains(&format!("HOME={}", w.home.display()).as_str()), "{text}");
    assert!(lines.contains(&format!("CARGO_HOME={}", w.cargo_home.display()).as_str()), "{text}");
    assert!(w.cargo_home.starts_with(&w.root), "cargo home {} outside the world", w.cargo_home.display());
    assert!(lines.contains(&"CARGO_NET_OFFLINE=true"), "{text}");
    assert!(lines.contains(&"GIT_CONFIG_NOSYSTEM=1"), "{text}");
    assert!(lines.contains(&format!("CCJIN_ACCEPT_MARK={}", w.marks.display()).as_str()), "{text}");
    assert!(lines.iter().any(|l| l.starts_with(&format!("PATH={}", bin_first.to_string_lossy()))), "{text}");
    assert!(!lines.iter().any(|l| l.starts_with("CODETEAM_")), "{text}");
    assert!(!lines.iter().any(|l| l.starts_with("CARGO_TARGET_DIR=")), "{text}");
}
