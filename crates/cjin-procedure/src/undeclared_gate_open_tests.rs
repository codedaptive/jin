// codechi:test zut
use crate::undeclared_gate_open::undeclared_gate_open;
use cjin_cases::ZoneConfig;
use cjin_nodes::Tree;

#[test]
fn the_gate_is_open_only_with_no_zone_asked_and_no_level_above_the_zones() {
    let zones = [ZoneConfig { name: "a".into(), paths: vec!["a".into()], shared: false }];
    let files = ["a/tests/x.rs", "c/tests/z.rs"].map(String::from);
    let levels = ["zut", "zit", "rit"].map(String::from);
    for (label, depth, zone_asked, expected) in [
        ("no zone asked, no level above the zones", 2, false, true),
        ("a zone asked, no level above the zones", 2, true, false),
        ("no zone asked, a level above the zones", 3, false, false),
        ("a zone asked, a level above the zones", 3, true, false),
    ] {
        let tree = Tree::build(&levels[..depth], &zones, &files);
        assert_eq!(undeclared_gate_open(&tree, zone_asked), expected, "{label}");
    }
}
