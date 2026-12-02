use std::fs;
use std::time::Duration;

use super::{wait_for_mark, World};

#[test]
#[ignore = "acceptance: make accept"]
fn true_when_the_lines_are_there() {
    let w = World::new();
    fs::write(&w.marks, "started\ncargo test\nstarted\n").unwrap();
    assert!(wait_for_mark(&w, "started", 2, Duration::from_secs(5)));
}

#[test]
#[ignore = "acceptance: make accept"]
fn false_after_the_limit_when_too_few() {
    let w = World::new();
    fs::write(&w.marks, "started\nstarted-ish\n").unwrap();
    assert!(!wait_for_mark(&w, "started", 2, Duration::from_millis(200)));
    assert!(!wait_for_mark(&w, "done", 1, Duration::from_millis(200)));
}
