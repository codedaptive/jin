// codechi:test zit
#![cfg(unix)]
mod common;

use common::{build_one, one_package, placed_after, rerun_with_cargo};
use std::time::{Duration, Instant};

#[test]
fn a_run_inside_its_bound_places_the_cache() {
    if rerun_with_cargo("a_run_inside_its_bound_places_the_cache") { return; }
    let dir = tempfile::tempdir().unwrap();
    let (top, state, sha) = one_package(dir.path());
    assert!(placed_after(&top, &state, &sha, |runner, config| {
        build_one(runner, config);
        cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(3600));
    }));
}
