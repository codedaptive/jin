// codechi:test zut
use cjin_cases::ZoneConfig;
use cjin_nodes::{Tree, ROOT};

fn tree() -> Tree {
    let levels = ["zut", "zit", "rit"].map(String::from);
    let zones = [
        ZoneConfig { name: "store".into(), paths: vec!["crates/store".into(), "crates/store-db/".into()], shared: false },
        ZoneConfig { name: "cli".into(), paths: vec!["crates/cli".into()], shared: false },
    ];
    let files = ["crates/store/src/lib.rs", "crates/store-db/src/lib.rs", "crates/store-db/tests/db.rs", "crates/cli/src/main.rs",
        "crates/clients/x.rs", "Makefile", "tests/whole.rs", "crates/store/src/lib.rs"].map(String::from);
    Tree::build(&levels, &zones, &files)
}

#[test]
fn the_repository_holds_its_zones_and_each_zone_its_units() {
    let tree = tree();
    let root = tree.root();
    assert_eq!(root.id, ROOT);
    assert_eq!(root.files.len(), 7);
    assert_eq!(root.children, ["zone:store", "zone:cli"]);
    assert_eq!(root.tier, 2);
    let store = tree.node("zone:store").unwrap();
    assert_eq!((store.tier, store.parent.as_deref()), (1, Some(ROOT)));
    assert_eq!(store.paths, ["crates/store", "crates/store-db"]);
    assert_eq!(store.files, ["crates/store-db/src/lib.rs", "crates/store-db/tests/db.rs", "crates/store/src/lib.rs"]);
    assert!(store.holds("crates/store/src/lib.rs") && !store.holds("crates/cli/src/main.rs"));
    let units: Vec<_> = tree.children("zone:store").iter().map(|n| (n.id.clone(), n.tier)).collect();
    assert_eq!(units[0], ("unit:crates/store-db/src/lib.rs".to_string(), 0));
    assert_eq!(units.len(), 3);
    assert!(tree.children("zone:none").is_empty());
}

#[test]
fn repository_children_follow_declared_zone_order() {
    let levels = ["zut", "zit", "rit"].map(String::from);
    let zones = [
        ZoneConfig { name: "b".into(), paths: vec!["b".into()], shared: false },
        ZoneConfig { name: "a".into(), paths: vec!["a".into()], shared: false },
    ];
    let tree = Tree::build(&levels, &zones, &["a/src.py".into(), "b/src.py".into()]);
    assert_eq!(tree.children(ROOT).iter().map(|node| node.id.as_str()).collect::<Vec<_>>(), ["zone:b", "zone:a"]);
}

#[test]
fn a_zone_holds_whole_path_parts_only() {
    let tree = tree();
    assert_eq!(tree.path_to("crates/clients/x.rs").iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), [ROOT]);
    assert_eq!(tree.path_to("crates/cli/src/main.rs").iter().map(|n| n.id.as_str()).collect::<Vec<_>>(),
        ["unit:crates/cli/src/main.rs", "zone:cli", ROOT]);
    assert!(tree.path_to("nowhere.rs").is_empty());
}

#[test]
fn a_level_covers_itself_and_the_levels_before_it() {
    let tree = tree();
    assert_eq!(tree.covered("zut").unwrap(), ["zut"]);
    assert_eq!(tree.covered("rit").unwrap(), ["zut", "zit", "rit"]);
    assert!(tree.covered("top").is_none());
}

#[test]
fn a_test_belongs_to_its_zone_at_a_zone_level_and_to_the_repository_above_it() {
    let tree = tree();
    assert_eq!(tree.owner("crates/store-db/tests/db.rs", "zut").unwrap().id, "zone:store");
    assert_eq!(tree.owner("crates/store-db/tests/db.rs", "zit").unwrap().id, "zone:store");
    assert_eq!(tree.owner("crates/store-db/tests/db.rs", "rit").unwrap().id, ROOT);
    assert_eq!(tree.owner("tests/whole.rs", "rit").unwrap().id, ROOT);
    let outside = tree.owner("tests/whole.rs", "zit").unwrap_err();
    assert_eq!(outside, "tests/whole.rs declares level zit, a level inside a zone, and lies in no zone of jin.toml.");
    assert!(tree.owner("tests/whole.rs", "top").unwrap_err().contains("which jin.toml's levels (zut, zit, rit) do not list"));
    assert_eq!(tree.owner("gone.rs", "rit").unwrap_err(), "gone.rs is not a file of the repository.");
}

#[test]
fn levels_past_the_top_tier_belong_to_the_repository() {
    let levels = ["a", "b", "c", "d"].map(String::from);
    let zones = [ZoneConfig { name: "z".into(), paths: vec!["z".into()], shared: false }];
    let tree = Tree::build(&levels, &zones, &["z/f.rs".to_string()]);
    assert_eq!(tree.owner("z/f.rs", "d").unwrap().id, ROOT);
    assert_eq!(tree.owner("z/f.rs", "a").unwrap().id, "zone:z");
}

#[test]
fn a_file_in_no_zone_belongs_to_the_repository_only() {
    let tree = tree();
    assert_eq!(tree.unzoned(), ["Makefile", "crates/clients/x.rs", "tests/whole.rs"]);
    assert!(tree.node("unit:Makefile").is_none());
    assert_eq!(tree.owner("crates/clients/x.rs", "rit").unwrap().id, ROOT);
}

#[test]
fn tiers_come_from_the_structure() {
    let levels = ["zut", "zit", "rit"].map(String::from);
    let none = Tree::build(&levels, &[], &["a.rs".to_string()]);
    assert_eq!(none.root().tier, 1);
    assert_eq!(none.owner("a.rs", "zut").unwrap().id, ROOT);
    let empty = [ZoneConfig { name: "z".into(), paths: vec!["z".into()], shared: false }];
    let tree = Tree::build(&levels, &empty, &["a.rs".to_string()]);
    assert_eq!((tree.root().tier, tree.node("zone:z").unwrap().tier), (2, 1));
    assert_eq!(tree.at_tier(1).iter().map(|n| n.id.as_str()).collect::<Vec<_>>(), ["zone:z"]);
    assert_eq!(tree.tier_of("zit"), Some(1));
    assert_eq!(tree.tier_of("rit"), Some(2));
    assert_eq!(tree.tier_of("top"), None);
}
