use std::ffi::OsStr;

use receipts::{Outcome, Verdict};

use super::pytest_read::pytest_read;
use super::recorded_runs::ROWS_VERBOSE;
use crate::runner::RunLeft;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

#[test]
fn reads_the_verdict_and_the_entries_of_one_run() {
    let log = RunLog::text(ROWS_VERBOSE);
    let left = RunLeft {
        code: 1,
        log: &log,
        results: None,
        broken_when: &[],
        cargo_home: Some(OsStr::new("/jin/cargo")),
    };
    let failed = TestEntry {
        message: Some("assert 2 == 3".to_string()),
        ..TestEntry::new("test_a.py::test_x[2-3]", TestOutcome::Failed)
    };
    assert_eq!(
        pytest_read(left),
        (
            Outcome { verdict: Verdict::Failed, reason: String::new(), exit_code: Some(1) },
            vec![
                TestEntry::new("test_a.py::test_x[1-1]", TestOutcome::Passed),
                failed,
                TestEntry::new("test_a.py::test_s", TestOutcome::Skipped),
            ]
        )
    );
}
