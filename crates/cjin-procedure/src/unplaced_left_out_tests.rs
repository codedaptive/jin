// codechi:test zut
use crate::cases::FileKind;
use crate::unplaced_left_out::unplaced_left_out;
use cjin_cases::ZoneConfig;
use cjin_nodes::Tree;

#[test]
fn an_unplaced_test_is_left_out_only_in_no_zone_with_no_level_above_the_zones() {
    let zones = [ZoneConfig { name: "a".into(), paths: vec!["a".into()], shared: false }];
    let files = ["a/tests/x.rs", "c/tests/z.rs"].map(String::from);
    let levels = ["zut", "zit", "rit"].map(String::from);
    for (label, depth, zone_asked, kind, file, expected) in [
        ("no zone, no level above the zones", 2, false, FileKind::Untold, "c/tests/", true),
        ("no zone, no level above the zones, a zone asked", 2, true, FileKind::Untold, "c/tests/", false),
        ("no zone, a level above the zones", 3, false, FileKind::Untold, "c/tests/", false),
        ("in a zone", 2, false, FileKind::Untold, "a/tests/", false),
        ("an undeclared file in no zone", 2, false, FileKind::Undeclared, "c/tests/z.rs", false),
    ] {
        let tree = Tree::build(&levels[..depth], &zones, &files);
        assert_eq!(unplaced_left_out(&tree, zone_asked, kind, file), expected, "{label}");
    }
}
