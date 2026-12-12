use receipts::{Outcome, Verdict};

use super::skipped_names::skipped_names;
use crate::{CheckRun, TestEntry, TestOutcome};

fn run_with(entries: Vec<TestEntry>) -> CheckRun {
    CheckRun {
        outcome: Outcome { verdict: Verdict::Proven, reason: String::new(), exit_code: Some(0) },
        entries,
        tests_not_counted: false,
        report: None,
        other_load: None,
        test_times: Vec::new(),
        code_before: None,
        code_after: None,
        missing: Vec::new(),
        results_file: None,
        moved_results: None,
    }
}

#[test]
fn skipped_names_lists_the_skipped_tests_sorted_once_each() {
    let rows: Vec<(&str, Vec<TestEntry>, Vec<&str>)> = vec![
        ("no entries", Vec::new(), Vec::new()),
        (
            "passed and failed only",
            vec![TestEntry::new("a::ok", TestOutcome::Passed), TestEntry::new("b::bad", TestOutcome::Failed)],
            Vec::new(),
        ),
        (
            "skipped out of order with a duplicate",
            vec![
                TestEntry::new("zeta::later", TestOutcome::Skipped),
                TestEntry::new("alpha::first", TestOutcome::Skipped),
                TestEntry::new("mid::ran", TestOutcome::Passed),
                TestEntry::new("zeta::later", TestOutcome::Skipped),
            ],
            vec!["alpha::first", "zeta::later"],
        ),
    ];
    for (case, entries, expected) in rows {
        assert_eq!(skipped_names(&run_with(entries)), expected, "{case}");
    }
}
