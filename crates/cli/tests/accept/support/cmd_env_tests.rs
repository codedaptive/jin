use std::process::Command;

use super::{cmd_env, World};

#[test]
#[ignore = "acceptance: make accept"]
fn a_child_sees_the_worlds_homes_offline_cargo_and_no_caller_variable() {
    let w = World::new();
    let mut cmd = Command::new("env");
    cmd.env("CODETEAM_ACCEPT_PROBE", "1").env("CARGO_TARGET_DIR", "/nowhere").env("CARGO_HOME", "/nowhere");
    cmd_env(&w, &mut cmd);
    let out = cmd.output().unwrap();
    assert!(out.status.success());
    let text = String::from_utf8_lossy(&out.stdout);
    let lines: Vec<&str> = text.lines().collect();

    assert!(lines.contains(&format!("HOME={}", w.home.display()).as_str()), "{text}");
    assert!(lines.contains(&format!("CARGO_HOME={}", w.cargo_home.display()).as_str()), "{text}");
    assert!(w.cargo_home.starts_with(&w.root), "cargo home {} outside the world", w.cargo_home.display());
    assert!(lines.contains(&"CARGO_NET_OFFLINE=true"), "{text}");
    assert!(lines.contains(&"GIT_CONFIG_NOSYSTEM=1"), "{text}");
    assert!(lines.contains(&format!("TN_ACCEPT_MARK={}", w.marks.display()).as_str()), "{text}");
    assert!(lines.iter().any(|l| l.starts_with(&format!("PATH={}:", w.bin.display()))), "{text}");
    assert!(!lines.iter().any(|l| l.starts_with("CODETEAM_")), "{text}");
    assert!(!lines.iter().any(|l| l.starts_with("CARGO_TARGET_DIR=")), "{text}");
}
