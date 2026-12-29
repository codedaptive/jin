// codechi:test zut
use crate::listing::remember_listing;
use crate::unlistable_nodes::unlistable_nodes;
use cjin_cases::{RunnerConfig, ZoneConfig};
use cjin_nodes::{Tree, ROOT};
use cjin_repo::FileStates;
use cjin_rows::{Row, WT};
use cjin_store::Inventories;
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

fn failed_listing(store: &Memory, states: &FileStates, source: &str, why: &str, read: &str) {
    remember_listing(store, states, source, Some(why)).unwrap();
    store.save_failed_inventory(source, "key", &[Row::new(WT, "common.py", read)], why).unwrap();
}

fn current(_: &Row) -> String {
    "1".into()
}

#[test]
fn current_failed_listings_block_only_overlapping_nodes() {
    let runners = [RunnerConfig {
        name: "py".into(), kind: "pytest".into(), roots: vec!["a".into(), "b".into()], program: None,
    }];
    let states = FileStates(BTreeMap::from([("a/test.py".into(), "1".into()), ("b/test.py".into(), "2".into())]));
    let empty = BTreeSet::new();
    let both = Memory::default();
    failed_listing(&both, &states, "py:b", "second", "1");
    failed_listing(&both, &states, "py:a", "first", "1");
    assert_eq!(unlistable_nodes(&both, &current, &runners, &runners, [ROOT], &overlaps, &parts, &empty).unwrap()[ROOT],
        vec![("py:a".into(), "first".into()), ("py:b".into(), "second".into())]);
    let skipped = BTreeSet::from(["py:a".to_string()]);
    assert_eq!(unlistable_nodes(&both, &current, &runners, &runners, [ROOT], &overlaps, &parts, &skipped).unwrap()[ROOT],
        vec![("py:b".into(), "second".into())]);
    let nested = Memory::default();
    failed_listing(&nested, &states, "py:a/test.py", "nested", "1");
    let skipped = BTreeSet::from(["py:a/test.py".to_string()]);
    assert!(unlistable_nodes(&nested, &current, &runners, &runners, ["zone:a"], &overlaps, &parts, &skipped).unwrap().is_empty());
    let part = Memory::default();
    failed_listing(&part, &states, "py:a/one", "part", "1");
    let skipped = BTreeSet::from(["py:a".to_string()]);
    assert!(unlistable_nodes(&part, &current, &runners, &runners, ["zone:a/one"], &overlaps, &parts, &skipped).unwrap().is_empty());
    let failed = |id: &str, source: &str| BTreeMap::from([(id.to_string(), vec![(source.to_string(), "broken".to_string())])]);
    for (id, source, read, cleared, expected) in [
        (ROOT, "py:b", "1", false, failed(ROOT, "py:b")),
        ("zone:a", "py:a", "1", false, failed("zone:a", "py:a")),
        ("zone:a", "py:a/test.py", "1", false, failed("zone:a", "py:a")),
        ("zone:a/one", "py:a/one/test.py", "1", false, failed("zone:a/one", "py:a")),
        ("zone:a/one", "py:a", "1", false, BTreeMap::new()),
        ("zone:a/one", "py:a/two", "1", false, BTreeMap::new()),
        ("zone:a", "py:b", "1", false, BTreeMap::new()),
        ("zone:a", "py:a", "1", true, failed("zone:a", "py:a")),
        ("zone:a", "py:a", "2", false, BTreeMap::new()),
    ] {
        let store = Memory::default();
        failed_listing(&store, &states, source, "broken", read);
        if cleared {
            remember_listing(&store, &states, source, None).unwrap();
        }
        let actual = unlistable_nodes(&store, &current, &runners, &runners, [id], &overlaps, &parts, &empty).unwrap();
        assert_eq!(actual, expected, "{id} {source} read={read} cleared={cleared}");
    }
    let store = Memory::default();
    failed_listing(&store, &states, "py:a", &"x".repeat(20_000), "1");
    let actual = unlistable_nodes(&store, &current, &runners, &runners, [ROOT], &overlaps, &parts, &empty).unwrap();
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
        failed_listing(&store, &states, source, why, "1");
        actual.push((source, unlistable_nodes(&store, &current, &runners, &runners, ["zone:a"], &overlaps, &parts, &empty).unwrap()));
        expected.push((source, BTreeMap::from([("zone:a".to_string(), vec![(source.to_string(), why.to_string())])])));
    }
    assert_eq!(actual, expected);
}
