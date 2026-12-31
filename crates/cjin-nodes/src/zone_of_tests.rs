// codechi:test zut
use crate::{zone_of, Tree};
use cjin_cases::ZoneConfig;

#[test]
fn zone_of_by_declared_paths() {
    let zones = [
        ZoneConfig { name: "outer".into(), paths: vec!["crates".into()], shared: false },
        ZoneConfig { name: "inner".into(), paths: vec!["crates/inner".into()], shared: false },
    ];
    let files = ["crates/inner/x.rs", "crates/other.rs", "crates-old/x.rs"].map(String::from);
    let tree = Tree::build(&[], &zones, &files);
    for (file, expected) in [
        ("crates/inner/x.rs", Some("zone:inner")),
        ("crates/other.rs", Some("zone:outer")),
        ("crates-old/x.rs", None),
        ("crates/inner/missing.rs", Some("zone:inner")),
    ] {
        assert_eq!(zone_of(&tree, file).as_deref(), expected, "{file}");
    }
}
