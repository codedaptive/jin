use std::time::Duration;

use super::{spawn_tn, wait_ran, World};

#[test]
#[ignore = "acceptance: make accept"]
fn spawning_tn_gives_a_child_that_exits() {
    let w = World::new();
    let ran = wait_ran(spawn_tn(&w, &w.root, &["--version"]), Duration::from_secs(60));
    assert!(ran.code.is_some(), "{}", ran.shown());
}
