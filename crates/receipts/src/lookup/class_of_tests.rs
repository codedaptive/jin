use serde_json::json;

use crate::receipt::{RunScope, Verdict};

use super::{class_of, fixture_reach, fixture_stored, Class};

#[test]
fn class_of_rows() {
    let whole = fixture_stored("a1", "linux-x86_64", 10, Verdict::Proven);
    let mut reach = fixture_reach("a2", "linux-x86_64", 10, Verdict::Proven, json!({}));
    reach.receipt.reach.as_mut().unwrap().base = "b".into();
    let mut no_file = whole.clone();
    no_file.scope = RunScope::NoCheckFile;
    let mut unavailable = whole.clone();
    unavailable.receipt.outcome.verdict = Verdict::NotAvailable;
    let mut only = whole.clone();
    only.receipt.only = Some(vec!["t::a".into()]);
    let mut missing = whole.clone();
    missing.scope = RunScope::Reach;
    let mut misplaced = reach.clone();
    misplaced.scope = RunScope::Whole;

    for (case, stored, expected) in [
        ("whole", whole, Some(Class::Whole)),
        ("no check file", no_file, Some(Class::Whole)),
        ("reach", reach, Some(Class::Reach("b"))),
        ("not available", unavailable, None),
        ("only names", only, None),
        ("reach without member", missing, None),
        ("whole with member", misplaced, None),
    ] {
        assert!(class_of(&stored) == expected, "{case}");
    }
}
