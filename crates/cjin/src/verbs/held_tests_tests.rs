// codechi:test zut
use super::held_tests::held_tests;
use super::init_listed::Unplaced;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn collects_tests_held_by_file() {
    let mut failed = Vec::new();
    for (label, file, held_rows, unplaced_rows, reader_rows, expected) in [
        (
            "held only",
            "tests/a.rs",
            vec![("tests/a.rs", vec!["held_a"])],
            vec![],
            vec![],
            vec!["held_a"],
        ),
        (
            "unplaced holder only",
            "tests/a.rs",
            vec![],
            vec![("tests/", vec![("unplaced_a", Some("tests/a.rs"))])],
            vec![],
            vec!["unplaced_a"],
        ),
        (
            "union deduplicates",
            "tests/a.rs",
            vec![("tests/a.rs", vec!["held_a", "shared"])],
            vec![("tests/", vec![("shared", Some("tests/a.rs")), ("unplaced_a", Some("tests/a.rs"))])],
            vec![],
            vec!["held_a", "shared", "unplaced_a"],
        ),
        (
            "other files excluded",
            "tests/a.rs",
            vec![("tests/a.rs", vec!["held_a"]), ("tests/b.rs", vec!["held_b"])],
            vec![("tests/", vec![("unplaced_a", Some("tests/a.rs")), ("unplaced_b", Some("tests/b.rs")), ("unknown", None)])],
            vec![],
            vec!["held_a", "unplaced_a"],
        ),
        (
            "neither",
            "tests/a.rs",
            vec![("tests/b.rs", vec!["held_b"])],
            vec![("tests/", vec![("unplaced_b", Some("tests/b.rs"))])],
            vec![],
            vec![],
        ),
        (
            "reader of file",
            "tests/a.rs",
            vec![],
            vec![],
            vec![("tests/a.rs", vec!["reader_a"])],
            vec!["reader_a"],
        ),
        (
            "reader of other file excluded",
            "tests/a.rs",
            vec![("tests/a.rs", vec!["held_a"])],
            vec![],
            vec![("tests/b.rs", vec!["reader_b"])],
            vec!["held_a"],
        ),
        (
            "held reader appears once",
            "tests/a.rs",
            vec![("tests/a.rs", vec!["shared"])],
            vec![],
            vec![("tests/a.rs", vec!["shared"])],
            vec!["shared"],
        ),
    ] {
        let result = std::panic::catch_unwind(|| {
            let held: BTreeMap<String, BTreeSet<String>> = held_rows.into_iter().map(|(path, ids)| {
                (path.to_string(), ids.into_iter().map(str::to_string).collect())
            }).collect();
            let unplaced: Unplaced = unplaced_rows.into_iter().map(|(folder, tests)| {
                (folder.to_string(), tests.into_iter().map(|(id, holder)| {
                    (id.to_string(), holder.map(str::to_string))
                }).collect())
            }).collect();
            let readers: BTreeMap<String, BTreeSet<String>> = reader_rows.into_iter().map(|(path, ids)| {
                (path.to_string(), ids.into_iter().map(str::to_string).collect())
            }).collect();
            let expected: BTreeSet<String> = expected.into_iter().map(str::to_string).collect();
            assert_eq!(held_tests(file, &held, &unplaced, &readers), expected, "{label}");
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
