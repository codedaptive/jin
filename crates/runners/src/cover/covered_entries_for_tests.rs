use checks::Cover;
use receipts::{check_cover_rules, CoverEntry, EntryContent};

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
    let expected = check_cover_rules(&check);
    assert_eq!((&rules.ignore, &rules.also), (&expected.ignore, &expected.also), "the rules returned are the check's");
    assert_eq!(paths, ["src/a.rs", "src/kept/gen.rs", "Cargo.lock"], "rules {rules:?}");
}
