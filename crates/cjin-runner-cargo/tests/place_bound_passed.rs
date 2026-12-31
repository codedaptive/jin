// codechi:test zit
#![cfg(unix)]
mod common;

use common::{build_one, one_package, placed_after};
use std::{process::Command, time::Instant};

const CHILD: &str = "CJIN_PLACE_BOUND_PASSED_CHILD";

#[test]
fn a_run_past_its_bound_does_not_try_to_place_the_cache() {
    if std::env::var_os(CHILD).is_none() {
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "a_run_past_its_bound_does_not_try_to_place_the_cache"])
            .env(CHILD, "1").env("CARGO", env!("CARGO")).output().unwrap();
        assert!(out.status.success(), "{out:?}");
        assert!(String::from_utf8_lossy(&out.stdout).contains("1 passed"), "{out:?}");
        assert!(!String::from_utf8_lossy(&out.stderr).contains("could not place"), "{out:?}");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let (top, state, sha) = one_package(dir.path());
    assert!(!placed_after(&top, &state, &sha, |runner, config| {
        build_one(runner, config);
        cjin_runner::bound_invocation(Instant::now());
    }));
}
