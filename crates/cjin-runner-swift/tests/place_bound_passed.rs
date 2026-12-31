// codechi:test zit
mod common;

use common::{pend_then_drop, Sandbox};
use std::time::Instant;

#[test]
fn a_run_past_its_bound_removes_the_working_folder_without_placing_the_pending_build() {
    let dir = Sandbox::new();
    let (cache, slot) = pend_then_drop(&dir, || cjin_runner::bound_invocation(Instant::now()));
    assert!(!cache.exists());
    assert!(!slot.exists());
}
