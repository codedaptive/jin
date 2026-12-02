use runners::{TestEntry, TestOutcome};

use super::skipped_names::skipped_names;

// What the receipts crate's scrub writes for `login password=hunter2`: `secret-` and the first 16 hex of its
// SHA-256, taken with `shasum -a 256`.
const HIDDEN: &str = "secret-0a2559a5afa0afe0";

/// A row: its name, the run's entries, and the names expected.
type Row = (&'static str, Vec<TestEntry>, Vec<&'static str>);

#[test]
fn skipped_names_names_each_skipped_entry_scrubbed_in_run_order() {
    let rows: Vec<Row> = vec![
        ("no entries", Vec::new(), Vec::new()),
        (
            "passed and failed entries are not named",
            vec![TestEntry::new("t_a", TestOutcome::Passed), TestEntry::new("t_b", TestOutcome::Failed)],
            Vec::new(),
        ),
        (
            "skipped entries in run order, not sorted",
            vec![
                TestEntry::new("t_z", TestOutcome::Skipped),
                TestEntry::new("t_a", TestOutcome::Passed),
                TestEntry::new("t_m", TestOutcome::Skipped),
            ],
            vec!["t_z", "t_m"],
        ),
        (
            "a secret-looking skipped name is scrubbed",
            vec![TestEntry::new("login password=hunter2", TestOutcome::Skipped)],
            vec![HIDDEN],
        ),
    ];
    for (name, entries, expected) in rows {
        assert_eq!(skipped_names(&entries), expected, "{name}");
    }
}
