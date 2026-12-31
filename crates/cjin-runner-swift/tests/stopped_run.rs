// codechi:test zit
mod common;

use common::{pend_then_drop, Sandbox};

#[test]
fn stopped_run_removes_the_working_folder_without_placing_the_pending_build() {
    let dir = Sandbox::new();
    let (cache, slot) = pend_then_drop(&dir, cjin_runner::request_stop);
    assert!(!cache.exists());
    assert!(!slot.exists());
}
