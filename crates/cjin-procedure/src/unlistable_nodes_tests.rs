// codechi:test zut
use crate::listing::remember_listing;
use crate::unlistable_nodes::unlistable_nodes;
use cjin_cases::{path_within, RunnerConfig};
use cjin_nodes::ROOT;
use cjin_repo::FileStates;
use std::collections::{BTreeMap, BTreeSet};
use store_memory::Memory;

#[test]
fn current_failed_listings_block_only_overlapping_nodes() {
    let runners = [RunnerConfig {
        name: "py".into(), kind: "pytest".into(), roots: vec!["a".into(), "b".into()], program: None,
    }];
    let states = FileStates(BTreeMap::from([("a/test.py".into(), "1".into()), ("b/test.py".into(), "2".into())]));
    let overlaps = |id: &str, root: &str| {
        let path = id.trim_start_matches("zone:");
        id == ROOT || root.is_empty() || path_within(path, root) || path_within(root, path)
    };
    let empty = BTreeSet::new();
    let both = Memory::default();
    remember_listing(&both, &states, "py:b", Some("second")).unwrap();
    remember_listing(&both, &states, "py:a", Some("first")).unwrap();
    assert_eq!(unlistable_nodes(&both, &states, &empty, &empty, &runners, [ROOT], &overlaps, &empty).unwrap()[ROOT],
        vec![("py:a".into(), "first".into()), ("py:b".into(), "second".into())]);
    let skipped = BTreeSet::from(["py:a".to_string()]);
    assert_eq!(unlistable_nodes(&both, &states, &empty, &empty, &runners, [ROOT], &overlaps, &skipped).unwrap()[ROOT],
        vec![("py:b".into(), "second".into())]);
    let nested = Memory::default();
    remember_listing(&nested, &states, "py:a/test.py", Some("nested")).unwrap();
    let skipped = BTreeSet::from(["py:a/test.py".to_string()]);
    assert!(unlistable_nodes(&nested, &states, &empty, &empty, &runners, ["zone:a"], &overlaps, &skipped).unwrap().is_empty());
    let failed = |id: &str, source: &str| BTreeMap::from([(id.to_string(), vec![(source.to_string(), "broken".to_string())])]);
    let left_test = BTreeSet::from(["a/test.py".to_string()]);
    for (id, source, cleared, left_out, expected) in [
        (ROOT, "py:b", false, &empty, failed(ROOT, "py:b")),
        ("zone:a", "py:a", false, &empty, failed("zone:a", "py:a")),
        ("zone:a", "py:a/test.py", false, &empty, failed("zone:a", "py:a")),
        ("zone:a", "py:a/test.py", false, &left_test, BTreeMap::new()),
        ("zone:a", "py:a", false, &left_test, failed("zone:a", "py:a")),
        ("zone:a", "py:b", false, &empty, BTreeMap::new()),
        ("zone:a", "py:a", true, &empty, BTreeMap::new()),
    ] {
        let store = Memory::default();
        remember_listing(&store, &states, source, Some("broken")).unwrap();
        if cleared {
            remember_listing(&store, &states, source, None).unwrap();
        }
        let actual = unlistable_nodes(&store, &states, left_out, &empty, &runners, [id], &overlaps, &empty).unwrap();
        assert_eq!(actual, expected, "{id} {source} cleared={cleared} left_out={left_out:?}");
    }
    let store = Memory::default();
    remember_listing(&store, &states, "py:a", Some(&"x".repeat(20_000))).unwrap();
    let actual = unlistable_nodes(&store, &states, &empty, &empty, &runners, [ROOT], &overlaps, &empty).unwrap();
    assert_eq!(actual[ROOT], vec![("py:a".into(), format!(
        "0 earlier lines (3,616 bytes) not shown\n{}", "x".repeat(16_384)
    ))]);
}
