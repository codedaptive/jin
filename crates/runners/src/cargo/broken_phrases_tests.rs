use super::BROKEN_PHRASES;
use crate::broken::find_broken;

fn found(line: &str) -> Option<String> {
    find_broken(&format!("   Compiling adder v0.1.0 (/tmp/adder)\n{line}\n"), BROKEN_PHRASES, &[])
}

#[test]
fn a_full_disk_is_broken() {
    let line = "error: failed to write /tmp/target/debug/deps/libadder.rlib: No space left on device (os error 28)";
    assert_eq!(found(line), Some(line.to_string()));
}

#[test]
fn a_lock_held_by_another_build_is_broken() {
    let line = "Blocking waiting for file lock on build directory";
    assert_eq!(found(line), Some(line.to_string()));
    let line = "Blocking waiting for file lock on package cache";
    assert_eq!(found(line), Some(line.to_string()));
}

#[test]
fn a_dependency_that_would_not_resolve_is_broken() {
    for line in [
        "error: failed to select a version for `serde`.",
        "error: no matching package named `serdee` found",
        "error: failed to load source for dependency `adder-core`",
    ] {
        assert_eq!(found(line), Some(line.to_string()), "{line}");
    }
}

#[test]
fn a_network_failure_is_broken() {
    for line in [
        "error: failed to download from `https://static.crates.io/crates/serde/1.0.210/download`",
        "warning: spurious network error (3 tries remaining): [6] Couldn't resolve host name",
        "  [6] Could not resolve host: index.crates.io",
        "error: network failure seems to have happened",
        "error: failed to update registry `crates-io`",
    ] {
        assert_eq!(found(line), Some(line.trim().to_string()), "{line}");
    }
}

#[test]
fn an_ordinary_run_has_no_broken_phrase() {
    let output = "running 1 test\ntest tests::a ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored\n";
    assert_eq!(find_broken(output, BROKEN_PHRASES, &[]), None);
}
