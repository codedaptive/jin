use super::cargo_list;
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::time::{Duration, Instant};

#[test]
fn cargo_list_stops_at_the_root_end_and_never_starts_after_it() {
    let dir = tempfile::tempdir().unwrap();
    let binary = dir.path().join("harness");
    let marker = dir.path().join("started");
    fs::write(&binary, "#!/bin/sh\n: > started\nexec sleep 30\n").unwrap();
    fs::set_permissions(&binary, fs::Permissions::from_mode(0o755)).unwrap();
    for active in [false, true] {
        let start = Instant::now();
        let end = if active { start + Duration::from_secs(1) } else { start };
        let error = cargo_list(&binary, dir.path(), Some(end)).unwrap_err();
        assert!(start.elapsed() < Duration::from_secs(3));
        assert_eq!(marker.exists(), active);
        assert!(error.starts_with("4:"), "{error}");
        assert!(error.contains("tool fault: listing-timeout"), "{error}");
        assert!(!cjin_runner::at_bound(&error), "{error}");
    }
}
