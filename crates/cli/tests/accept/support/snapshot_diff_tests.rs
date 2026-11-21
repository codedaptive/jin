use std::collections::BTreeMap;

use super::snapshot_diff;

fn snap(files: &[(&str, &str)]) -> BTreeMap<String, Vec<u8>> {
    files.iter().map(|(p, t)| (p.to_string(), t.as_bytes().to_vec())).collect()
}

#[test]
fn the_same_files_give_none() {
    assert_eq!(snapshot_diff(&snap(&[("a", "1"), ("b", "2")]), &snap(&[("a", "1"), ("b", "2")])), None);
}

#[test]
fn a_new_file_is_added() {
    assert_eq!(snapshot_diff(&snap(&[("a", "1")]), &snap(&[("a", "1"), ("b", "2")])), Some("added b".into()));
}

#[test]
fn a_gone_file_is_removed() {
    assert_eq!(snapshot_diff(&snap(&[("a", "1"), ("b", "2")]), &snap(&[("b", "2")])), Some("removed a".into()));
}

#[test]
fn other_bytes_are_changed() {
    assert_eq!(snapshot_diff(&snap(&[("a", "1")]), &snap(&[("a", "2")])), Some("changed a".into()));
}

#[test]
fn the_first_difference_in_path_order_is_named() {
    let a = snap(&[("a", "1"), ("c", "3")]);
    let b = snap(&[("b", "2"), ("c", "4")]);
    assert_eq!(snapshot_diff(&a, &b), Some("removed a".into()));
}
