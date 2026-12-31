// codechi:test zit
#![cfg(unix)]
mod common;

use cjin_runner::Runner;
use common::{build_one, built_target, git, one_package, placed_after, rerun_with_cargo};
use std::fs;

#[test]
fn a_failed_rebuild_cancels_the_pending_cache() {
    if rerun_with_cargo("a_failed_rebuild_cancels_the_pending_cache") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, state, sha) = one_package(dir.path());
    assert!(!placed_after(&top, &state, &sha, |runner, config| {
        build_one(runner, config);
        runner.finish_builds();
        fs::write(top.join("one/src/lib.rs"), "pub fn value() -> u32 { missing }\n").unwrap();
        assert!(runner.list(config, "one").is_err());
    }));
}

#[test]
fn a_program_build_keeps_the_pending_cache_only_when_it_succeeds() {
    if rerun_with_cargo("a_program_build_keeps_the_pending_cache_only_when_it_succeeds") { return; }
    let rows = [("builds", "fn main() {}\n"), ("fails", "fn main() { missing }\n")];
    let outcomes = rows.map(|(case, source)| {
        let dir = tempfile::tempdir().unwrap();
        let (top, state, sha) = one_package(dir.path());
        fs::create_dir_all(top.join("two/src")).unwrap();
        fs::write(top.join("Cargo.toml"), "[workspace]\nmembers=['one','two']\nresolver='2'\n").unwrap();
        fs::write(top.join("two/Cargo.toml"), "[package]\nname='two'\nversion='0.1.0'\nedition='2021'\n").unwrap();
        fs::write(top.join("two/src/main.rs"), source).unwrap();
        git(&top, &["add", "."]);
        let mut built = false;
        let placed = placed_after(&top, &state, &sha, |runner, _| {
            runner.prebuild_cargo(&["one".into(), "two".into()]);
            built = built_target(runner).join("debug/two").is_file();
        });
        (case, built, placed)
    });
    assert_eq!(outcomes, [("builds", true, true), ("fails", false, false)]);
}
