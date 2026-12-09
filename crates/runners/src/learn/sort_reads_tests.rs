use std::collections::BTreeSet;

use checks::{Check, Cover, Kind};
use super::sort_reads;

#[test]
fn sort_reads_classifies_tracked_reads() {
    let mut check = Check::new(
        "example".into(), "jin.toml".into(), vec!["true".into()], Kind::Command,
        Cover::Paths(vec!["src".into()]),
    );
    check.also = vec!["fixtures/kept.txt".into(), "src/kept/".into()];
    check.ignore = vec!["Cargo.lock".into(), "gen.rs".into()];
    check.results = Some("results.xml".into());
    let rows = [
        ("src/a.rs", true, "neither"),
        ("fixtures/d.txt", true, "left_out"),
        ("target/out.bin", false, "neither"),
        ("jin.toml", true, "neither"),
        ("validation/jin/r.json", true, "neither"),
        ("Cargo.toml", true, "neither"),
        ("results.xml", true, "neither"),
        ("Cargo.lock", true, "left_out"),
        ("src/gen.rs", true, "ignored"),
        ("fixtures/gen.rs", true, "left_out"),
        ("fixtures/kept.txt", true, "neither"),
        ("src/kept/gen.rs", true, "neither"),
    ];
    let read: BTreeSet<String> = rows.iter().map(|(path, _, _)| (*path).into()).collect();
    let tracked: BTreeSet<String> = rows.iter().filter(|(_, tracked, _)| *tracked).map(|(path, _, _)| (*path).into()).collect();
    let (left_out, ignored) = sort_reads(&read, &tracked, &check, &[], &BTreeSet::from(["Cargo.toml".into()]));
    let mut mismatches = Vec::new();
    for (path, _, expected) in rows {
        let actual = (left_out.contains(path), ignored.contains(path));
        let wanted = (expected == "left_out", expected == "ignored");
        if actual != wanted {
            mismatches.push((path, actual, wanted));
        }
    }
    assert!(mismatches.is_empty(), "(path, actual, expected): {mismatches:?}");
    assert_eq!(left_out, BTreeSet::from(["Cargo.lock".into(), "fixtures/d.txt".into(), "fixtures/gen.rs".into()]));
    assert_eq!(ignored, BTreeSet::from(["src/gen.rs".into()]));
}
