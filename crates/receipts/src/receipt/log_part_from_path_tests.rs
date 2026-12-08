use std::fs;

use tempfile::TempDir;

use super::log_part_from_path;

#[test]
fn log_part_from_path_counts_and_hashes_the_file() {
    let scratch = TempDir::new().unwrap();
    let path = scratch.path().join("run.log");
    fs::write(&path, b"line one\n").unwrap();
    let part = log_part_from_path(&path).unwrap();
    assert_eq!(part.chars, 9);
    // `printf 'line one\n' | shasum -a 256`.
    assert_eq!(part.hash, "31f21b1dae81d3f32f40e38134bc688e6f7df4f08dde1d7d2cda3c4b59104e1c");
    assert!(log_part_from_path(&scratch.path().join("missing.log")).is_err());
}
