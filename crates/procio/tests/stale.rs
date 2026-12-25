// codechi:test zit
use std::process::{Command, Stdio};

#[test]
fn stale() {
    let mut child = Command::new(std::env::current_exe().unwrap())
        .arg("--list").stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap();
    let dead = child.id();
    child.wait().unwrap();
    let start = procio::own_start();
    for (row, pid, recorded, expected) in [
        ("dead child", dead, start, true),
        ("matching start", std::process::id(), start, false),
        ("later start", std::process::id(), start - 10_000_000_000, true),
    ] {
        assert_eq!(procio::stale(pid, recorded), expected, "{row}");
    }
}
