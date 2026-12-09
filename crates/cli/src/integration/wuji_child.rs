//! wuji_child: reruns one test in two children of the test binary, one whose PATH holds `git` and `sh` and no
//! `ccwuji`, one whose PATH also holds a `ccwuji` stub, so the test's expected fix follows the case each child was
//! given, whatever the machine has installed.
//!
//! No sibling unit test: it is test support, and the tests that call it exercise it.
use std::fs;
use std::os::unix::fs::{symlink, PermissionsExt};
use std::process::Command;

use super::scratch_repo::Scratch;

/// Called first in a test, as `let Some(wuji) = wuji_child(name) else { return };`. In the parent
/// (`JIN_ZIT_CHILD_PATH` unset) it reruns the test `name` (its full path, run `--exact`) in two children: one whose
/// PATH holds only `git` and `sh`, with `JIN_ZIT_WUJI=0`, and one whose PATH also holds an executable `ccwuji` stub
/// that fails when run, with `JIN_ZIT_WUJI=1`. It asserts that each child ran exactly 1 test and passed, then returns
/// None, so the parent skips the test's body. In a child it returns Some(whether its PATH holds `ccwuji`).
pub(super) fn wuji_child(test: &str) -> Option<bool> {
    if std::env::var_os("JIN_ZIT_CHILD_PATH").is_some() {
        return Some(std::env::var_os("JIN_ZIT_WUJI").is_some_and(|wuji| wuji == "1"));
    }
    for wuji in [false, true] {
        let bin = Scratch::new();
        for program in ["git", "sh"] {
            symlink(procio::which(program).unwrap(), bin.0.join(program)).unwrap();
        }
        if wuji {
            bin.write("ccwuji", "#!/bin/sh\necho 'ccwuji: stub, not to be run' >&2\nexit 1\n");
            fs::set_permissions(bin.0.join("ccwuji"), fs::Permissions::from_mode(0o755)).unwrap();
        }
        let output = Command::new(std::env::current_exe().unwrap())
            .args([test, "--exact", "--nocapture", "--test-threads=1"])
            .env("PATH", &bin.0)
            .env("JIN_ZIT_CHILD_PATH", "1")
            .env("JIN_ZIT_WUJI", if wuji { "1" } else { "0" })
            .output().unwrap();
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);
        let said = format!("wuji={wuji} child stdout:\n{stdout}\nchild stderr:\n{stderr}");
        assert!(stdout.lines().any(|line| line == "running 1 test"), "{said}");
        assert!(output.status.success(), "{said}");
        assert!(stdout.lines().any(|line| line.starts_with("test result: ok. 1 passed;")), "{said}");
    }
    None
}
