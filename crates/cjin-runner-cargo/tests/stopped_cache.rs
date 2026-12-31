// codechi:test zit
#![cfg(unix)]
mod common;

use common::{build_one, one_package, placed_after, rerun_with_cargo};
use std::path::PathBuf;

#[test]
fn stopped_run_removes_its_working_folder_without_placing_the_cache() {
    if rerun_with_cargo("stopped_run_removes_its_working_folder_without_placing_the_cache") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, state, sha) = one_package(dir.path());
    let mut target = PathBuf::new();
    let placed = placed_after(&top, &state, &sha, |runner, config| {
        target = build_one(runner, config);
        cjin_runner::request_stop();
    });
    assert!(!placed);
    assert!(!target.exists());
}
