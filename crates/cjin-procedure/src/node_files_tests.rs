use super::node_files;
use cjin_nodes::Tree;
use cjin_repo::FileStates;
use std::collections::BTreeMap;

#[test]
fn only_node_files_are_mapped_including_absent_states() {
    let tree = Tree::build(&[], &[], &["a.rs".into(), "b.rs".into()]);
    let states = FileStates(BTreeMap::from([("a.rs".into(), "abc".into()), ("outside.rs".into(), "def".into())]));
    let files = node_files(tree.root(), &states);
    for (label, file, expected) in [
        ("present", "a.rs", Some("abc")),
        ("missing state", "b.rs", Some("-")),
        ("outside node", "outside.rs", None),
    ] {
        assert_eq!(files.get(file).map(String::as_str), expected, "{label}");
    }
}
