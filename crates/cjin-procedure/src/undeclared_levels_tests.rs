// codechi:test zut
use crate::undeclared_levels::undeclared_levels;
use cjin_cases::ZoneConfig;
use cjin_nodes::Tree;

#[test]
fn places_by_tier() {
    let zones = [ZoneConfig { name: "a".into(), paths: vec!["a".into()] }];
    let files = ["a/x.rs".into(), "b/y.rs".into()];
    let levels = ["zut", "zit", "rit"].map(String::from);
    for (row, count, zone, expected) in [
        ("both", 3, Some("zone:a"), vec![("zone:a", "zut"), ("repo", "rit")]),
        ("repository", 3, None, vec![("repo", "rit")]),
        ("zone", 2, Some("zone:a"), vec![("zone:a", "zut")]),
        ("no place", 2, None, vec![]),
    ] {
        let tree = Tree::build(&levels[..count], &zones, &files);
        let places = undeclared_levels(&tree, zone);
        assert_eq!(places.iter().map(|(n, l)| (n.as_str(), l.as_str())).collect::<Vec<_>>(), expected, "{row}");
    }
}
