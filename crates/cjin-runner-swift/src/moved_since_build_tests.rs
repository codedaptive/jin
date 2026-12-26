// codechi:test zut
use super::moved_since_build;
use cjin_rows::{Row, WT};
use std::collections::BTreeMap;

type Case = (&'static str, &'static [(&'static str, &'static str)], &'static [(&'static str, &'static str)],
    Option<&'static str>, &'static [&'static str]);

#[test]
fn moved_since_build_names_a_changed_or_never_equal_member() {
    let cases: [Case; 5] = [
        ("same", &[("a", "1"), ("b", "2")], &[("a", "1"), ("b", "2")], None, &["1", "2"]),
        ("differing", &[("a", "1"), ("b", "3")], &[("a", "1"), ("b", "2")], Some("b"), &["1", "2"]),
        ("unreadable", &[("a", "unreadable:")], &[("a", "unreadable:")], Some("a"), &["unreadable:"]),
        ("unchecked", &[("a", "unchecked")], &[("a", "unchecked")], Some("a"), &["unchecked"]),
        ("missing", &[("a", "1"), ("b", "2")], &[("a", "1")], Some("b"), &["1", "2"]),
    ];
    let failed: Vec<_> = cases.iter().filter(|(_, members, built, want, after)| {
        let mut members: Vec<Row> = members.iter().map(|(name, hash)| Row::new(WT, *name, *hash)).collect();
        let built: BTreeMap<String, String> = built.iter().map(|(name, hash)| (name.to_string(), hash.to_string())).collect();
        let moved = moved_since_build(&mut members, &built);
        moved.as_deref() != *want || members.iter().map(|row| row.hash.as_str()).collect::<Vec<_>>() != *after
    }).map(|(name, ..)| *name).collect();
    assert!(failed.is_empty(), "{failed:?}");
}
