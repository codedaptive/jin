// codechi:test zut
use crate::unlistable_nodes::unlistable_nodes;
use cjin_cases::{path_within, RunnerConfig};
use cjin_nodes::ROOT;
use std::collections::BTreeMap;

#[test]
fn current_failed_listings_block_only_overlapping_nodes() {
    let runners = [RunnerConfig {
        name: "py".into(), kind: "pytest".into(), roots: vec!["a".into(), "b".into()], program: None,
    }];
    let overlaps = |id: &str, root: &str| {
        let path = id.trim_start_matches("zone:");
        id == ROOT || root.is_empty() || path_within(path, root) || path_within(root, path)
    };
    for (id, source, cleared, expected) in [
        (ROOT, "py:b", false, BTreeMap::from([(ROOT.to_string(), ("py:b".into(), "broken".into()))])),
        ("zone:a", "py:a", false, BTreeMap::from([("zone:a".into(), ("py:a".into(), "broken".into()))])),
        ("zone:a", "py:b", false, BTreeMap::new()),
        ("zone:a", "py:a", true, BTreeMap::new()),
    ] {
        let note = |root: &str| Ok((!cleared && root == source).then(|| "broken".to_string()));
        let actual = unlistable_nodes(&runners, &[(id.into(), Vec::new())], &overlaps, &note).unwrap();
        assert_eq!(actual, expected, "{id} {source} cleared={cleared}");
    }
}
