// codechi:test zut
use crate::left_out_folder;
use std::collections::BTreeSet;

#[test]
fn left_out_folder_asks_cjin_rows_about_the_named_folder() {
    let tracked: BTreeSet<String> = ["a/m.rs", "b/x.rs"].map(String::from).into();
    let left_out: BTreeSet<String> = ["a/m.rs".to_string()].into();
    let all: BTreeSet<String> = ["top.rs", "a/m.rs"].map(String::from).into();
    let rows = [
        ("left_out", "a", &left_out, &tracked, true),
        ("present", "b", &left_out, &tracked, false),
        ("top_empty", "", &all, &all, true),
        ("top_dot", ".", &all, &all, true),
    ];
    let failures: Vec<_> = rows.into_iter()
        .filter(|(_, folder, left_out, tracked, want)| left_out_folder(folder, left_out, tracked) != *want)
        .map(|(name, ..)| name).collect();
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
