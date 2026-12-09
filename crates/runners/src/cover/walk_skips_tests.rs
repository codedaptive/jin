use std::collections::HashSet;

use super::left_out_type::LeftOut;
use super::walk_skips::walk_skips;

#[test]
fn walk_skips_left_out_files_and_unheld_ignored_paths() {
    let files = |path: &str| LeftOut { files: HashSet::from([path.to_owned()]), ..LeftOut::default() };
    let held_under_a = LeftOut { held: vec!["a/b".to_owned()], ..LeftOut::default() };
    let rows = [
        ("empty, not ignored", LeftOut::default(), false, false),
        ("in files, not ignored", files("a"), false, true),
        ("in files, ignored", files("a"), true, true),
        ("ignored, nothing held", LeftOut::default(), true, true),
        ("ignored, held under it", held_under_a, true, false),
        ("not ignored, not in files, not held", files("c"), false, false),
    ];
    for (name, left, ignored, expected) in rows {
        assert_eq!(walk_skips(&left, "a", ignored), expected, "row {name}");
    }
}
