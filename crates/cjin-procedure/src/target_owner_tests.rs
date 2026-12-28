use crate::target_owner::target_owner;
use cjin_cases::ZoneConfig;
use cjin_nodes::{Tree, ROOT};

#[test]
fn target_owner_uses_a_file_in_the_folder_at_the_chosen_level() {
    let zones = ["a", "b"].map(|name| ZoneConfig { name: name.into(), paths: vec![name.into()], shared: false });
    let files = ["a/src/lib.rs", "b/src/lib.rs"].map(String::from);
    let tree = Tree::build(&["zut", "zit", "rit"].map(String::from), &zones, &files);
    for (folder, level, expected) in [
        ("a/src/", "zut", Some("zone:a")),
        ("a/src/", "rit", Some(ROOT)),
        ("b/src/", "zut", Some("zone:b")),
        ("a/tests/", "zut", None),
    ] {
        assert_eq!(target_owner(&tree, folder, level).as_deref(), expected, "{folder} at {level}");
    }
}
