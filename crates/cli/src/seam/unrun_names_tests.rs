use super::unrun_names::unrun_names;
use runners::{TestEntry, TestOutcome};

// What the receipts crate's scrub writes for `login password=hunter2`: `secret-` and the first 16 hex of its
// SHA-256, taken with `shasum -a 256`.
const HIDDEN: &str = "secret-0a2559a5afa0afe0";

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|name| name.to_string()).collect()
}

/// A row: its name, the names asked for, the run's entries, and the names expected not to have run.
type Row = (&'static str, Vec<String>, Vec<TestEntry>, Vec<String>);

#[test]
fn unrun_names_keeps_the_requested_names_no_run_entry_answers() {
    let rows: Vec<Row> = vec![
        ("every name ran", names(&["t_a", "t_b"]), vec![
            TestEntry::new("t_a", TestOutcome::Passed),
            TestEntry::new("t_b", TestOutcome::Failed),
        ], names(&[])),
        ("a hidden name ran under its raw name", names(&[HIDDEN]), vec![
            TestEntry::new("login password=hunter2", TestOutcome::Passed),
        ], names(&[])),
        ("a hidden name whose test did not run", names(&["t_a", HIDDEN]), vec![
            TestEntry::new("t_a", TestOutcome::Passed),
        ], names(&[HIDDEN])),
        ("a skipped entry did not run", names(&["t_a"]), vec![TestEntry::new("t_a", TestOutcome::Skipped)], names(&["t_a"])),
        ("a run with no entries ran none", names(&["t_b", "t_a"]), Vec::new(), names(&["t_b", "t_a"])),
    ];
    for (name, requested, entries, expected) in rows {
        assert_eq!(unrun_names(&requested, &entries), expected, "{name}");
    }
}
