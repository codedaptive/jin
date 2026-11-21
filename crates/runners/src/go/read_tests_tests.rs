use super::json_entries_tests::{entry, TABLE_JSON};
use super::plain_entries_tests::{TABLE_PLAIN, TABLE_V};
use super::read_tests::read_tests;
use crate::TestOutcome::{self, Failed, Passed, Skipped};

/// (name, outcome) of each entry, sorted by name: `-json` lists a parent after its rows, `-v` before them.
fn outcomes(output: &str) -> Vec<(String, TestOutcome)> {
    let mut found: Vec<_> = read_tests(output).into_iter().map(|entry| (entry.name, entry.outcome)).collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

#[test]
fn read_tests_reads_json_and_plain_runs_alike() {
    let table = [
        ("TestFail", Failed),
        ("TestPass", Passed),
        ("TestSkip", Skipped),
        ("TestTable", Failed),
        ("TestTable/case_1", Passed),
        ("TestTable/case_2", Failed),
    ];
    let table: Vec<(String, TestOutcome)> = table.iter().map(|(name, outcome)| (name.to_string(), *outcome)).collect();
    assert_eq!(outcomes(TABLE_JSON), table);
    assert_eq!(outcomes(TABLE_V), table);
}

#[test]
fn read_tests_of_a_plain_run_without_v_gives_only_the_failures() {
    assert_eq!(
        read_tests(TABLE_PLAIN),
        vec![
            entry("TestFail", Failed, Some("t_test.go:6"), Some("want 2, got 3")),
            entry("TestTable", Failed, Some("t_test.go:12"), Some("bad row")),
            entry("TestTable/case_2", Failed, Some("t_test.go:12"), Some("bad row")),
        ]
    );
}
