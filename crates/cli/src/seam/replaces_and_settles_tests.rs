use super::replaces_and_settles::replaces_and_settles;
use receipts::Verdict;

/// One row: its name, the found ids, the settled ids, the verdict, and the expected replaces and settles.
type Row<'a> = (&'a str, &'a [&'a str], &'a [&'a str], Verdict, &'a [&'a str], &'a [&'a str]);

#[test]
fn replaces_and_settles_preserves_order_and_separates_disputes() {
    let rows: &[Row] = &[
        ("plain rerun", &["old", "new"], &[], Verdict::Proven, &["old", "new"], &[]),
        ("dispute already found", &["old", "new"], &["old", "new"], Verdict::Proven, &["old", "new"], &["old", "new"]),
        ("dispute not found", &["old", "new"], &["new", "other"], Verdict::Failed, &["old", "new", "other"], &["new", "other"]),
        ("not available", &["old", "new"], &["old", "other"], Verdict::NotAvailable, &[], &[]),
        ("nothing", &[], &[], Verdict::Proven, &[], &[]),
    ];
    let mut failures = Vec::new();
    for &(name, found, settles, verdict, expected_replaces, expected_settles) in rows {
        let strings = |ids: &[&str]| ids.iter().map(|id| (*id).to_string()).collect();
        let (replaces, settled) = replaces_and_settles(strings(found), strings(settles), &verdict);
        if replaces != expected_replaces || settled != expected_settles {
            failures.push(format!("{name}: got ({replaces:?}, {settled:?}), expected ({expected_replaces:?}, {expected_settles:?})"));
        }
        if !settled.iter().all(|id| replaces.contains(id)) {
            failures.push(format!("{name}: settles is not a subset of replaces"));
        }
        if replaces.iter().enumerate().any(|(i, id)| replaces[..i].contains(id)) {
            failures.push(format!("{name}: duplicate in replaces: {replaces:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
