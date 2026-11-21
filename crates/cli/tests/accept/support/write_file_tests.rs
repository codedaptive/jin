use std::fs;

use super::{write_file, World};

#[test]
fn writes_a_nested_path_making_its_folders() {
    let w = World::new();
    write_file(&w.root, "a/b/c.txt", "hello");
    assert_eq!(fs::read_to_string(w.root.join("a/b/c.txt")).unwrap(), "hello");
}

#[test]
fn overwrites_an_existing_file() {
    let w = World::new();
    write_file(&w.root, "f.txt", "one");
    write_file(&w.root, "f.txt", "two");
    assert_eq!(fs::read_to_string(w.root.join("f.txt")).unwrap(), "two");
}
