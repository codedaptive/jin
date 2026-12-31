// codechi:test zut
use crate::product_place::product_place;
use cjin_cases::ZoneConfig;
use cjin_nodes::Tree;

#[test]
fn a_product_test_is_placed_at_the_lowest_level_of_its_zone_only() {
    let zones = ["a", "b"].map(|name| ZoneConfig { name: name.into(), paths: vec![name.into()], shared: false });
    let files = ["a/x.rs", "b/y.rs", "c/z.rs"].map(String::from);
    let tree = Tree::build(&["zut", "zit", "rit"].map(String::from), &zones, &files);
    for (label, file, expected) in [
        ("in a zone", "a/x.rs", Some(("zone:a", "zut"))),
        ("in another zone", "b/y.rs", Some(("zone:b", "zut"))),
        ("in no zone", "c/z.rs", None),
    ] {
        let found = product_place(&tree, file);
        assert_eq!(found.as_ref().map(|(node, level)| (node.as_str(), level.as_str())), expected, "{label}");
    }
}
