use std::fs;

use super::{cargo_runs, World};

#[test]
fn counts_only_cargo_test_lines() {
    let w = World::new();
    assert_eq!(cargo_runs(&w), 0);
    fs::write(&w.marks, "cargo test\nstarted\ncargo test --doc\ndone\nnot cargo test\n").unwrap();
    assert_eq!(cargo_runs(&w), 2);
}
