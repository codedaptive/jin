use super::parent_pid;

#[test]
fn reads_parent_pid() {
    for (pid, expected) in [
        #[cfg(unix)]
        (std::process::id(), Some(std::os::unix::process::parent_id())),
        (u32::MAX, None),
        #[cfg(target_os = "macos")]
        (1, Some(0)),
    ] {
        assert_eq!(parent_pid(pid), expected, "pid {pid}");
    }
}
