use super::json_entries_tests::{entry, TABLE_JSON};
use super::plain_entries_tests::{TABLE_PLAIN, TABLE_V};
use super::read_tests::read_tests;
use crate::text::RunLog;
use crate::TestOutcome::{self, Failed, Passed, Skipped};

/// (name, outcome) of each entry, sorted by name: `-json` lists a parent after its rows, `-v` before them.
fn outcomes(output: &str) -> Vec<(String, TestOutcome)> {
    let entries = read_tests(&RunLog::text(output));
    let mut found: Vec<_> = entries.into_iter().map(|entry| (entry.name, entry.outcome)).collect();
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

/// `go test -v ./...` recorded with go 1.27.3 in a throwaway module: a plainly written `go test ./...` with the `-v`
/// that `report_command` adds. Verbatim.
const PLAIN_WITH_V: &str = concat!(
    "=== RUN   TestPass\n",
    "--- PASS: TestPass (0.00s)\n",
    "=== RUN   TestFail\n",
    "    m_test.go:8: want 2, got 3\n",
    "--- FAIL: TestFail (0.00s)\n",
    "=== RUN   TestSkip\n",
    "    m_test.go:12: not here\n",
    "--- SKIP: TestSkip (0.00s)\n",
    "=== RUN   TestSub\n",
    "=== RUN   TestSub/case_one\n",
    "--- PASS: TestSub (0.00s)\n",
    "    --- PASS: TestSub/case_one (0.00s)\n",
    "FAIL\n",
    "FAIL\texample.com/m\t0.093s\n",
    "FAIL\n",
);

#[test]
fn read_tests_of_a_plain_check_with_the_added_v_gives_every_test() {
    assert_eq!(
        read_tests(&RunLog::text(PLAIN_WITH_V)),
        vec![
            entry("TestPass", Passed, None, None),
            entry("TestFail", Failed, Some("m_test.go:8"), Some("want 2, got 3")),
            entry("TestSkip", Skipped, None, None),
            entry("TestSub", Passed, None, None),
            entry("TestSub/case_one", Passed, None, None),
        ]
    );
}

#[test]
fn read_tests_of_a_plain_run_without_v_gives_only_the_failures() {
    assert_eq!(
        read_tests(&RunLog::text(TABLE_PLAIN)),
        vec![
            entry("TestFail", Failed, Some("t_test.go:6"), Some("want 2, got 3")),
            entry("TestTable", Failed, Some("t_test.go:12"), Some("bad row")),
            entry("TestTable/case_2", Failed, Some("t_test.go:12"), Some("bad row")),
        ]
    );
}
