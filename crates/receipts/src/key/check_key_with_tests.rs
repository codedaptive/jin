use checks::{read_checks, CheckFile};

use crate::cover::{CoverEntry, EntryContent};

use super::check_key_with;

#[test]
fn the_code_part_takes_the_digest_given() {
    let text = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\ncovers = [\"src/\"]\n";
    let files = vec![CheckFile { path: "jin.toml".into(), text: text.into() }];
    let read = read_checks(&files, &|_| true);
    assert_eq!(read.problems, Vec::new());
    let a = CoverEntry { path: "src/a.rs".into(), content: EntryContent::File { executable: false, bytes: b"fn a() {}".to_vec() } };
    let key = check_key_with(&[&a], &read.checks[0], &files, &|entry| format!("d:{}", entry.path)).unwrap();
    // sha256("src/a.rs\0d:src/a.rs\n"), from shasum.
    assert_eq!(key.code, "10c39632b667e1297cf8b48009e119736b2efadc3dd87b95cd55d681abf5b3e9");
}
