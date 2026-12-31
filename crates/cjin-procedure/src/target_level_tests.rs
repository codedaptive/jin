use crate::target_level::target_level;
use cjin_cases::ZoneConfig;
use cjin_nodes::Tree;
use std::collections::BTreeMap;

#[test]
fn target_level_uses_tree_order_among_declarations_in_the_folder() {
    let zones = ["a", "b"].map(|name| ZoneConfig { name: name.into(), paths: vec![name.into()], shared: false });
    let files = ["a/src/f.rs", "a/src/sub/g.rs", "a/src_extra/h.rs", "b/src/lib.rs"].map(String::from);
    let tree = Tree::build(&["zut", "zit", "rit"].map(String::from), &zones, &files);
    let declared = BTreeMap::from([
        ("a/src/f.rs".into(), "rit".into()),
        ("a/src/sub/g.rs".into(), "zit".into()),
        ("a/src_extra/h.rs".into(), "zut".into()),
    ]);
    for (folder, expected) in [("a/", Some("zut")), ("a/src/", Some("zit")), ("b/src/", None)] {
        assert_eq!(target_level(&tree, folder, &declared).as_deref(), expected, "{folder}");
    }
}
