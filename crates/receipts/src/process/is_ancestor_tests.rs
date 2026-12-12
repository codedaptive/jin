use crate::is_ancestor;

#[test]
fn recognizes_only_ancestors() {
    for (pid, expected) in [
        #[cfg(any(target_os = "macos", target_os = "linux"))]
        (std::os::unix::process::parent_id(), true),
        (std::process::id(), false),
        (0, false),
        (u32::MAX, false),
    ] {
        assert_eq!(is_ancestor(pid), expected, "pid {pid}");
    }
}
