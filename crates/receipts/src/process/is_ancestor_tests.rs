use crate::process::is_ancestor;

#[cfg(unix)]
fn grandparent_id() -> u32 {
    let output = std::process::Command::new("ps")
        .args(["-o", "ppid=", "-p"])
        .arg(std::os::unix::process::parent_id().to_string())
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap().trim().parse().unwrap()
}

#[test]
fn recognizes_only_ancestors() {
    for (pid, expected) in [
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        (std::os::unix::process::parent_id(), true),
        #[cfg(unix)]
        (grandparent_id(), true),
        #[cfg(target_os = "linux")]
        (1, true),
        (std::process::id(), false),
        (0, false),
        (u32::MAX, false),
    ] {
        assert_eq!(is_ancestor(pid), expected, "pid {pid}");
    }
}
