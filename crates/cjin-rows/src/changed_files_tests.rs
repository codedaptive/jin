use crate::changed_files;
use std::collections::BTreeMap;

#[test]
fn changed_files_reports_changed_paths() {
    let cases: &[(&str, &[(&str, &str)], &[(&str, &str)], &[&str])] = &[
        ("edited", &[("a", "1")], &[("a", "2")], &["a"]),
        ("new", &[], &[("a", "1")], &["a"]),
        ("gone", &[("a", "1")], &[], &["a"]),
        ("same readable", &[("a", "1")], &[("a", "1")], &[]),
        ("same unreadable", &[("a", "unreadable:3:x")], &[("a", "unreadable:3:x")], &["a"]),
        ("readable to unreadable", &[("a", "1")], &[("a", "unreadable:3:x")], &["a"]),
        ("unreadable to readable", &[("a", "unreadable:3:x")], &[("a", "1")], &["a"]),
        ("sorted union", &[("z", "1"), ("b", "old"), ("d", "unreadable:3:x"), ("c", "1")],
            &[("y", "1"), ("b", "new"), ("d", "unreadable:3:x"), ("c", "1")], &["b", "d", "y", "z"]),
    ];
    let mut failures = Vec::new();
    for (label, then, now, expected) in cases {
        let map = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
            pairs.iter().map(|(path, state)| (path.to_string(), state.to_string())).collect()
        };
        let actual = changed_files(&map(then), &map(now));
        if actual.iter().map(String::as_str).collect::<Vec<_>>() != *expected {
            failures.push((*label, actual, *expected));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
