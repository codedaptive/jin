// codechi:test zut
use super::file_levels::file_levels;
use cjin_cases::ZoneConfig;
use cjin_nodes::Tree;

#[test]
fn chooses_levels_for_a_file() {
    let levels = ["zut", "zit", "rit"].map(String::from);
    let zones = [ZoneConfig { name: "a".into(), paths: vec!["a".into()], shared: false }];
    let tree = Tree::build(&levels, &zones, &["a/x.rs".into()]);
    let mut failed = Vec::new();
    for (label, product, lowest, expected) in [
        ("product lowest", true, Some(&levels[0]), vec!["zut"]),
        ("product no lowest", true, None, vec![]),
        ("undeclared in zone", false, Some(&levels[0]), vec!["zut", "rit"]),
    ] {
        let result = std::panic::catch_unwind(|| {
            assert_eq!(file_levels(&tree, None, "a/x.rs", product, lowest), expected, "{label}");
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
