use checks::Cover;
use receipts::{CoverEntry, EntryContent};

use super::cover_check::cover_check;
use super::covered_entries_for::covered_entries_for;

#[test]
fn covered_entries_for_selects_in_order_with_the_checks_rules() {
    let mut check = cover_check(Cover::Paths(vec!["src".into()]), Some("cargo"));
    check.ignore = vec!["gen.rs".into()];
    check.also = vec!["src/kept/gen.rs".into()];
    let entries: Vec<CoverEntry> = ["src/a.rs", "src/gen.rs", "src/kept/gen.rs", "lib/x.rs", "Cargo.lock", "jin.toml"]
        .iter()
        .map(|path| CoverEntry { path: (*path).into(), content: EntryContent::file(false, b"x".to_vec()) })
        .collect();
    let (rules, covered) = covered_entries_for(&entries, &check, &[]);
    let paths: Vec<&str> = covered.iter().map(|entry| entry.path.as_str()).collect();
    let rows: [(&str, bool); 3] = [
        ("rules.ignore", rules.ignore == ["gen.rs"]),
        ("rules.also", rules.also == ["src/kept/gen.rs"]),
        ("selected paths", paths == ["src/a.rs", "src/kept/gen.rs", "Cargo.lock"]),
    ];
    let failures: Vec<&str> = rows.iter().filter(|row| !row.1).map(|row| row.0).collect();
    assert!(failures.is_empty(), "{failures:?} rules {rules:?} paths {paths:?}");
}
