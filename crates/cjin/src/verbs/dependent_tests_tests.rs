// codechi:test zut
use super::dependent_tests::dependent_tests;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn collects_tests_held_by_or_reading_path() {
    let mut failed = Vec::new();
    for (label, path, known_rows, reader_rows, held_rows, expected) in [
        (
            "known test held by path",
            "tests/a.rs",
            vec![("held_a", "tests/a.rs", true)],
            vec![],
            vec![],
            vec!["held_a"],
        ),
        (
            "reader in another file",
            "tests/a.rs",
            vec![("reader_b", "tests/b.rs", false)],
            vec![("reader_b", "group_b")],
            vec![],
            vec!["reader_b"],
        ),
        (
            "other known nonreader excluded",
            "tests/a.rs",
            vec![("held_a", "tests/a.rs", false), ("other_b", "tests/b.rs", true)],
            vec![],
            vec![],
            vec!["held_a"],
        ),
        (
            "held reader with two keys appears once",
            "tests/a.rs",
            vec![("shared", "tests/a.rs", true)],
            vec![("shared", "group_one"), ("shared", "group_two")],
            vec![],
            vec!["shared"],
        ),
        (
            "nothing",
            "tests/a.rs",
            vec![],
            vec![],
            vec![],
            vec![],
        ),
        (
            "stored held absent from known",
            "tests/a.rs",
            vec![],
            vec![],
            vec!["stored_a"],
            vec!["stored_a"],
        ),
        (
            "stored held known reader appears once",
            "tests/a.rs",
            vec![("shared", "tests/a.rs", true)],
            vec![("shared", "group_one")],
            vec!["shared"],
            vec!["shared"],
        ),
    ] {
        let result = std::panic::catch_unwind(|| {
            let known: BTreeMap<String, (String, bool)> = known_rows.into_iter().map(|(id, file, product)| {
                (id.to_string(), (file.to_string(), product))
            }).collect();
            let readers: BTreeSet<(String, String)> = reader_rows.into_iter().map(|(id, key)| {
                (id.to_string(), key.to_string())
            }).collect();
            let held: BTreeSet<String> = held_rows.into_iter().map(str::to_string).collect();
            let expected: BTreeSet<String> = expected.into_iter().map(str::to_string).collect();
            assert_eq!(dependent_tests(path, &known, readers, held), expected, "{label}");
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
