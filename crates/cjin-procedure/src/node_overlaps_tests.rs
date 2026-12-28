// codechi:test zut
use crate::node_overlaps::node_overlaps;
use cjin_cases::ZoneConfig;
use cjin_nodes::{Tree, ROOT};

#[test]
fn a_root_overlaps_a_node_that_holds_it_or_that_it_holds() {
    let zones = [
        ZoneConfig { name: "a".into(), paths: vec!["a".into()], shared: false },
        ZoneConfig { name: "one".into(), paths: vec!["a/one".into()], shared: false },
    ];
    let tree = Tree::build(&["zut".into()], &zones, &[]);
    for (id, root, expected) in [
        (ROOT, "b", true),
        ("zone:a", "", true),
        ("zone:a", "a/v2", true),
        ("zone:one", "a", true),
        ("zone:a", "b", false),
        ("zone:one", "a/two", false),
        ("zone:one", "ab", false),
    ] {
        assert_eq!(node_overlaps(&tree, id, root), expected, "{id} {root}");
    }
}
