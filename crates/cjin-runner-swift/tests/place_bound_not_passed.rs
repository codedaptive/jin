// codechi:test zit
mod common;

use common::{pend_then_drop, Sandbox};
use std::time::{Duration, Instant};

#[test]
fn a_run_inside_its_bound_places_the_pending_build_and_removes_the_working_folder() {
    let dir = Sandbox::new();
    let (cache, slot) = pend_then_drop(&dir, || cjin_runner::bound_invocation(Instant::now() + Duration::from_secs(3600)));
    assert!(cache.join("product").is_file());
    assert!(!slot.exists());
}
