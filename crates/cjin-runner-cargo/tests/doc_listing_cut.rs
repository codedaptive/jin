// codechi:test zit
#![cfg(unix)]
mod common;

use common::{built_target, one_package, placed_after, rerun_with_cargo};
use std::{fs, os::unix::fs::PermissionsExt, path::Path, time::Duration};

#[test]
fn a_doc_test_listing_that_does_not_succeed_places_no_cache() {
    if rerun_with_cargo("a_doc_test_listing_that_does_not_succeed_places_no_cache") { return; }
    cjin_runner::set_limits(Duration::from_secs(30), Duration::from_secs(20));
    let real = Path::new(env!("CARGO")).with_file_name("rustdoc");
    let rows = [("failed", "exit 1"), ("cut short", "sleep 300")];
    let outcomes = rows.map(|(case, body)| {
        let dir = tempfile::tempdir().unwrap();
        let (top, state, sha) = one_package(dir.path());
        let rustdoc = state.join("fixture-rustdoc");
        let started = state.join("rustdoc-started");
        fs::write(&rustdoc, format!("#!/bin/sh\n: > '{}'\n{body}\n", started.display())).unwrap();
        fs::set_permissions(&rustdoc, fs::Permissions::from_mode(0o755)).unwrap();
        let config = top.join(".cargo/config.toml");
        let text = fs::read_to_string(&config).unwrap();
        fs::write(&config, text.replace(&format!("rustdoc='{}'", real.display()), &format!("rustdoc='{}'", rustdoc.display()))).unwrap();
        fs::write(top.join("one/src/lib.rs"), "/// ```\n/// assert_eq!(one::value(), 1);\n/// ```\npub fn value() -> u32 { 1 }\n").unwrap();
        let placed = placed_after(&top, &state, &sha, |runner, _| {
            runner.prebuild_cargo(&["one".into()]);
            built_target(runner);
        });
        (case, started.is_file(), placed)
    });
    assert_eq!(outcomes, [("failed", true, false), ("cut short", true, false)]);
}
