use std::fs;

use super::{marks, World};

#[test]
fn reads_the_marks_file() {
    let w = World::new();
    assert_eq!(marks(&w), "");
    fs::write(&w.marks, "started\ncargo test\n").unwrap();
    assert_eq!(marks(&w), "started\ncargo test\n");
}

#[test]
fn a_missing_marks_file_reads_empty() {
    let w = World::new();
    fs::remove_file(&w.marks).unwrap();
    assert_eq!(marks(&w), "");
}
