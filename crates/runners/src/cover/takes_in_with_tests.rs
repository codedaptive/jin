use checks::{Check, Cover, Kind};
use receipts::check_cover_rules;

use super::takes_in_with;
use crate::run::pinning_files_for;

#[test]
fn takes_in_with_keeps_covered_paths_less_ignored_unless_also() {
    let mut check = Check::new(
        "example".into(), "jin.toml".into(), vec!["true".into()], Kind::Command,
        Cover::Paths(vec!["src".into()]),
    );
    check.ignore = vec!["gen.rs".into()];
    check.also = vec!["src/kept/gen.rs".into()];
    let rules = check_cover_rules(&check);
    let pins = pinning_files_for(None);
    let rows = [
        ("src/a.rs", true),
        ("lib/b.rs", false),
        ("src/gen.rs", false),
        ("src/kept/gen.rs", true),
        ("jin.toml", false),
    ];
    let mismatches: Vec<(&str, bool)> = rows
        .into_iter()
        .filter(|(path, expected)| takes_in_with(path, &check, &[], pins, &rules) != *expected)
        .collect();
    assert!(mismatches.is_empty(), "(path, expected): {mismatches:?}");
}
