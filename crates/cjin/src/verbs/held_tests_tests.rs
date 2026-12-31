// codechi:test zut
use super::held_tests::held_tests;
use super::init_listed::Unplaced;
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn collects_tests_held_by_file() {
    let mut failed = Vec::new();
    for (label, file, held_rows, unplaced_rows, expected) in [
        (
            "held only",
            "tests/a.rs",
            vec![("tests/a.rs", vec!["held_a"])],
            vec![],
            vec!["held_a"],
        ),
        (
            "unplaced holder only",
            "tests/a.rs",
            vec![],
            vec![("tests/", vec![("unplaced_a", Some("tests/a.rs"))])],
            vec!["unplaced_a"],
        ),
        (
            "union deduplicates",
            "tests/a.rs",
            vec![("tests/a.rs", vec!["held_a", "shared"])],
            vec![("tests/", vec![("shared", Some("tests/a.rs")), ("unplaced_a", Some("tests/a.rs"))])],
            vec!["held_a", "shared", "unplaced_a"],
        ),
        (
            "other files excluded",
            "tests/a.rs",
            vec![("tests/a.rs", vec!["held_a"]), ("tests/b.rs", vec!["held_b"])],
            vec![("tests/", vec![("unplaced_a", Some("tests/a.rs")), ("unplaced_b", Some("tests/b.rs")), ("unknown", None)])],
            vec!["held_a", "unplaced_a"],
        ),
        (
            "neither",
            "tests/a.rs",
            vec![("tests/b.rs", vec!["held_b"])],
            vec![("tests/", vec![("unplaced_b", Some("tests/b.rs"))])],
            vec![],
        ),
        (
            "folder placement with no holder excluded",
            "tests/a.rs",
            vec![],
            vec![("tests/", vec![("t", None)])],
            vec![],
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
            let expected: BTreeSet<String> = expected.into_iter().map(str::to_string).collect();
            assert_eq!(held_tests(file, &held, &unplaced), expected, "{label}");
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
