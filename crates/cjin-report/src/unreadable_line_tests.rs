// codechi:test zut
use super::unreadable_line::unreadable_line;
use crate::UnreadableKind;
use std::collections::BTreeSet;

#[test]
fn names_unreadable_file_and_dependent_tests() {
    let mut failed = Vec::new();
    for (label, file, ids) in [
        ("no tests", "tests/a.rs", vec![]),
        ("one test", "tests/a.rs", vec!["cargo:tests/a.rs::x"]),
        ("two tests", "tests/a.rs", vec!["cargo:tests/a.rs::x", "py:tests/test_b.py::test_b"]),
        ("space in path", "some folder/test_b.py", vec!["py:tests/test_b.py::test_b"]),
    ] {
        let result = std::panic::catch_unwind(|| {
            let tests: BTreeSet<String> = ids.iter().map(|id| (*id).to_string()).collect();
            let line = unreadable_line(&UnreadableKind::TestFile, file, &tests);
            assert!(line.contains(file), "{label}: {line}");
            assert!(line.contains("unreadable"), "{label}: {line}");
            assert!(!line.contains("codechi:test"), "{label}: {line}");
            assert!(!line.contains('\n'), "{label}: {line}");
            if tests.is_empty() {
                assert!(line.contains("no test Jin knows"), "{label}: {line}");
                assert!(!line.contains("the tests that depend on it"), "{label}: {line}");
            } else {
                assert!(line.contains("the tests that depend on it"), "{label}: {line}");
            }
            let mut previous = 0;
            for id in &tests {
                assert_eq!(line.matches(id).count(), 1, "{label}: {line}");
                let position = line.find(id).unwrap();
                assert!(position >= previous, "{label}: {line}");
                previous = position + id.len();
            }
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn names_uncollected_file_and_dependent_tests() {
    let mut failed = Vec::new();
    for (label, ids, expected) in [
        (
            "no tests",
            vec![],
            "a/test_x.py is unreadable, so its tests are unknown and none of them run; no test Jin knows depends on it.",
        ),
        (
            "two tests",
            vec!["py:a/test_x.py::b", "py:a/test_x.py::a"],
            "a/test_x.py is unreadable, so its tests are unknown and none of them run; the tests that depend on it: py:a/test_x.py::a, py:a/test_x.py::b.",
        ),
    ] {
        let result = std::panic::catch_unwind(|| {
            let tests = ids.into_iter().map(String::from).collect();
            let line = unreadable_line(&UnreadableKind::Uncollected, "a/test_x.py", &tests);
            assert_eq!(line, expected, "{label}");
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn names_unreadable_product_file_and_reading_tests() {
    let mut failed = Vec::new();
    for (label, ids, expected) in [
        (
            "no tests",
            vec![],
            "a/input.txt is unreadable, so Jin cannot tell whether it changed; no test Jin knows depends on it.",
        ),
        (
            "one test",
            vec!["py:a/test_one.py::test_one"],
            "a/input.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:a/test_one.py::test_one.",
        ),
        (
            "two tests",
            vec!["py:a/test_three.py::test_three", "py:a/test_one.py::test_one"],
            "a/input.txt is unreadable, so Jin cannot tell whether it changed; the tests that depend on it: py:a/test_one.py::test_one, py:a/test_three.py::test_three.",
        ),
    ] {
        let result = std::panic::catch_unwind(|| {
            let tests: BTreeSet<String> = ids.iter().map(|id| (*id).to_string()).collect();
            let line = unreadable_line(&UnreadableKind::Product, "a/input.txt", &tests);
            assert_eq!(line, expected, "{label}");
            assert!(!line.contains("declares a level"), "{label}: {line}");
            assert!(!line.contains("undeclared"), "{label}: {line}");
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
