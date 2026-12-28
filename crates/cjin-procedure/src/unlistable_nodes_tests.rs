// codechi:test zut
use crate::listing::remember_listing;
use crate::unlistable_nodes::unlistable_nodes;
use cjin_cases::{RunnerConfig, ZoneConfig};
use cjin_nodes::{Tree, ROOT};
use cjin_repo::FileStates;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;
use store_memory::Memory;

static TREE: LazyLock<Tree> = LazyLock::new(|| {
    let zones = ["a", "a/one", "a/two", "a/b", "c"].map(|path| ZoneConfig { name: path.into(), paths: vec![path.into()], shared: false });
    Tree::build(&["zut".into()], &zones, &[])
});

pub(super) fn parts(id: &str, runner: &RunnerConfig, root: &str) -> Vec<String> {
    crate::node_parts::node_parts(&TREE, id, runner, root)
}

pub(super) fn overlaps(id: &str, root: &str) -> bool {
    crate::node_overlaps::node_overlaps(&TREE, id, root)
}

#[test]
fn current_failed_listings_block_only_overlapping_nodes() {
    let runners = [RunnerConfig {
        name: "py".into(), kind: "pytest".into(), roots: vec!["a".into(), "b".into()], program: None,
    }];
    let states = FileStates(BTreeMap::from([("a/test.py".into(), "1".into()), ("b/test.py".into(), "2".into())]));
    let empty = BTreeSet::new();
    let both = Memory::default();
    remember_listing(&both, &states, "py:b", Some("second")).unwrap();
    remember_listing(&both, &states, "py:a", Some("first")).unwrap();
    assert_eq!(unlistable_nodes(&both, &states, &runners, &runners, [ROOT], &overlaps, &parts, &empty).unwrap()[ROOT],
        vec![("py:a".into(), "first".into()), ("py:b".into(), "second".into())]);
    let skipped = BTreeSet::from(["py:a".to_string()]);
    assert_eq!(unlistable_nodes(&both, &states, &runners, &runners, [ROOT], &overlaps, &parts, &skipped).unwrap()[ROOT],
        vec![("py:b".into(), "second".into())]);
    let nested = Memory::default();
    remember_listing(&nested, &states, "py:a/test.py", Some("nested")).unwrap();
    let skipped = BTreeSet::from(["py:a/test.py".to_string()]);
    assert!(unlistable_nodes(&nested, &states, &runners, &runners, ["zone:a"], &overlaps, &parts, &skipped).unwrap().is_empty());
    let part = Memory::default();
    remember_listing(&part, &states, "py:a/one", Some("part")).unwrap();
    let skipped = BTreeSet::from(["py:a".to_string()]);
    assert!(unlistable_nodes(&part, &states, &runners, &runners, ["zone:a/one"], &overlaps, &parts, &skipped).unwrap().is_empty());
    let failed = |id: &str, source: &str| BTreeMap::from([(id.to_string(), vec![(source.to_string(), "broken".to_string())])]);
    for (id, source, cleared, expected) in [
        (ROOT, "py:b", false, failed(ROOT, "py:b")),
        ("zone:a", "py:a", false, failed("zone:a", "py:a")),
        ("zone:a", "py:a/test.py", false, failed("zone:a", "py:a")),
        ("zone:a/one", "py:a/one/test.py", false, failed("zone:a/one", "py:a")),
        ("zone:a/one", "py:a", false, BTreeMap::new()),
        ("zone:a/one", "py:a/two", false, BTreeMap::new()),
        ("zone:a", "py:b", false, BTreeMap::new()),
        ("zone:a", "py:a", true, BTreeMap::new()),
    ] {
        let store = Memory::default();
        remember_listing(&store, &states, source, Some("broken")).unwrap();
        if cleared {
            remember_listing(&store, &states, source, None).unwrap();
        }
        let actual = unlistable_nodes(&store, &states, &runners, &runners, [id], &overlaps, &parts, &empty).unwrap();
        assert_eq!(actual, expected, "{id} {source} cleared={cleared}");
    }
    let store = Memory::default();
    remember_listing(&store, &states, "py:a", Some(&"x".repeat(20_000))).unwrap();
    let actual = unlistable_nodes(&store, &states, &runners, &runners, [ROOT], &overlaps, &parts, &empty).unwrap();
    assert_eq!(actual[ROOT], vec![("py:a".into(), format!(
        "0 earlier lines (3,616 bytes) not shown\n{}", "x".repeat(16_384)
    ))]);
}

#[test]
fn failed_listings_answer_only_for_their_configured_root() {
    let runners = [RunnerConfig {
        name: "py".into(), kind: "pytest".into(), roots: vec!["a".into(), "a/n".into()], program: None,
    }];
    let states = FileStates(BTreeMap::from([
        ("a/test.py".into(), "1".into()), ("a/n/test.py".into(), "2".into()),
    ]));
    let empty = BTreeSet::new();
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    for (source, why) in [("py:a/n", "nested failed"), ("py:a", "parent failed")] {
        let store = Memory::default();
        remember_listing(&store, &states, source, Some(why)).unwrap();
        actual.push((source, unlistable_nodes(&store, &states, &runners, &runners, ["zone:a"], &overlaps, &parts, &empty).unwrap()));
        expected.push((source, BTreeMap::from([("zone:a".to_string(), vec![(source.to_string(), why.to_string())])])));
    }
    assert_eq!(actual, expected);
}
