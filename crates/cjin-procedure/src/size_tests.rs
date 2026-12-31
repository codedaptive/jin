use super::Size;
use std::collections::HashMap;

#[test]
fn grouped_members_are_covered_by_one_file_time_in_both_size_lines() {
    let mut size = Size::default();
    for test in ["a", "b"] {
        size.roots.insert(test.into(), "cargo:pkg".into());
        size.record(test, Some("pkg/"), None);
    }
    size.account(HashMap::from([(("cargo:pkg".into(), "pkg/".into()), 1700)]));
    assert_eq!((size.tests, size.ms, size.without), (2, 1700, 0));
    for plan in [false, true] {
        assert!(size.line(plan).contains("2 s"), "plan={plan}");
    }
}

#[test]
fn nodes_sharing_a_file_count_each_member_and_the_overhead_once() {
    let mut size = Size::default();
    for node in [[("a", 230), ("b", 120)], [("a", 230), ("c", 80)]] {
        for (test, ms) in node {
            size.roots.insert(test.into(), "py:.".into());
            size.record(test, Some("test.py"), Some(ms));
        }
    }
    size.account(HashMap::from([(("py:.".into(), "test.py".into()), 55)]));
    assert_eq!((size.tests, size.ms, size.without), (3, 485, 0));
}

#[test]
fn equal_paths_in_different_sources_do_not_share_time_or_coverage() {
    let mut size = Size::default();
    for (test, source) in [("a", "py:."), ("b", "py:sub"), ("c", "other:.")] {
        size.roots.insert(test.into(), source.into());
        size.record(test, Some("sub/test.py"), None);
    }
    size.account(HashMap::from([
        (("py:.".into(), "sub/test.py".into()), 150),
        (("py:sub".into(), "sub/test.py".into()), 300),
    ]));
    assert_eq!((size.tests, size.ms, size.without), (3, 450, 1));
}

#[test]
fn a_single_measured_test_needs_no_file_time() {
    let mut size = Size::default();
    size.record("solo", Some("single.rs"), Some(240));
    size.account(HashMap::new());
    assert_eq!((size.tests, size.ms, size.without), (1, 240, 0));
}
