//! child_path: reruns one test in a child of the test binary whose PATH holds `git` and no `jj`, or a `jj` stub that
//! exits 1, so a test can rely on jj being missing or failing whatever the machine has installed.
//!
//! No sibling unit test: it is test support, and the tests that call it exercise it.
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::process::Command;

use super::scratch_repo::Scratch;

/// Called first in a test, as `if !child_path(name, failing_jj) { return; }`. In the parent it reruns the test `name`
/// (its full path, run `--exact`) in a child whose PATH holds `git` and, with `failing_jj`, `sh`, `true` and a `jj`
/// that prints a failure and exits 1; it asserts that the child ran exactly 1 test and passed, then returns false, so
/// the parent skips the test's body. In the child (`JIN_ZIT_CHILD_PATH` set) it returns true: run the body.
pub(super) fn child_path(test: &str, failing_jj: bool) -> bool {
    if std::env::var_os("JIN_ZIT_CHILD_PATH").is_some() {
        return true;
    }
    let bin = Scratch::new();
    symlink(procio::which("git").unwrap(), bin.0.join("git")).unwrap();
    if failing_jj {
        for program in ["sh", "true"] {
            symlink(procio::which(program).unwrap(), bin.0.join(program)).unwrap();
        }
        bin.write("jj", "#!/bin/sh\necho 'jj: stub failure' >&2\nexit 1\n");
        fs::set_permissions(bin.0.join("jj"), fs::Permissions::from_mode(0o755)).unwrap();
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args([test, "--exact", "--nocapture", "--test-threads=1"])
        .env("PATH", &bin.0)
        .env("JIN_ZIT_CHILD_PATH", "1")
        .output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stdout.lines().any(|line| line == "running 1 test"), "child stdout:\n{stdout}\nchild stderr:\n{stderr}");
    assert!(output.status.success(), "child stdout:\n{stdout}\nchild stderr:\n{stderr}");
    assert!(stdout.lines().any(|line| line.starts_with("test result: ok. 1 passed;")), "child stdout:\n{stdout}\nchild stderr:\n{stderr}");
    false
}
