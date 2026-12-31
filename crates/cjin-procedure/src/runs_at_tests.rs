use crate::runs_at::runs_at;
use crate::Declared::{Listed, Undeclared, Unlisted};
use cjin_cases::ZoneConfig;
use cjin_nodes::Tree;

#[test]
fn runs_at_requires_a_listed_level_that_places_the_file() {
    let zones = [ZoneConfig { name: "a".into(), paths: vec!["a".into()], shared: false }];
    let files = ["a/x.rs", "top/y.rs"].map(String::from);
    let tree = Tree::build(&["zut", "zit", "rit"].map(String::from), &zones, &files);
    for (file, declared, expected) in [
        ("a/x.rs", Listed("zut".into()), true),
        ("top/y.rs", Listed("zut".into()), false),
        ("top/y.rs", Listed("rit".into()), true),
        ("a/x.rs", Undeclared, false),
        ("a/x.rs", Unlisted("other".into()), false),
    ] {
        assert_eq!(runs_at(&tree, file, &declared), expected, "{file}: {declared:?}");
    }
}
