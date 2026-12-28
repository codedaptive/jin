use super::placed_at;
use crate::Declared;
use cjin_cases::ZoneConfig;
use cjin_nodes::Tree;

#[test]
fn placement_requires_both_node_and_level() {
    let zones = [ZoneConfig { name: "a".into(), paths: vec!["a".into()], shared: false }];
    let tree = Tree::build(&["zut", "zit", "rit"].map(String::from), &zones, &["a/x.rs".into()]);
    let zut = Declared::Listed("zut".into());
    for (label, declared, place, expected) in [
        ("listed place", &zut, ("zone:a", "zut"), true),
        ("wrong node", &zut, ("repo", "zut"), false),
        ("wrong level", &zut, ("zone:a", "zit"), false),
        ("undeclared zone", &Declared::Undeclared, ("zone:a", "zut"), true),
        ("undeclared repository", &Declared::Undeclared, ("repo", "rit"), true),
        ("mixed places", &Declared::Undeclared, ("zone:a", "rit"), false),
    ] {
        assert_eq!(placed_at(&tree, "a/x.rs", declared, place), expected, "{label}");
    }
}
