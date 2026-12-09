use super::read_tests;
use super::recorded_runs::*;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

// pytest-rerunfailures is not installed here, so these two are written from its output form, not recorded: a `RERUN`
// status per try it reran, in `-v`'s per-test lines and, with `-rR`, as `RERUN <node id>` lines in its own summary.
const RERUN_VERBOSE: &str = "test_r.py::test_flaky RERUN                                              [ 50%]
test_r.py::test_flaky PASSED                                             [ 50%]
test_r.py::test_broken RERUN                                             [100%]
test_r.py::test_broken RERUN                                             [100%]
test_r.py::test_broken FAILED                                            [100%]
=========================== short test summary info ============================
FAILED test_r.py::test_broken - assert False
==================== 1 failed, 1 passed, 3 rerun in 0.05s =====================
";
const RERUN_SUMMARY: &str = "=========================== rerun test summary info ============================
RERUN test_r.py::test_flaky
RERUN test_r.py::test_broken
RERUN test_r.py::test_broken
=========================== short test summary info ============================
FAILED test_r.py::test_broken - assert False
==================== 1 failed, 1 passed, 3 rerun in 0.05s =====================
";

fn entry(name: &str, outcome: TestOutcome, message: Option<&str>) -> TestEntry {
    TestEntry { message: message.map(str::to_string), ..TestEntry::new(name, outcome) }
}

#[test]
fn one_entry_per_node_id_each_row_its_own() {
    use TestOutcome::{Failed, Passed, Skipped};
    let rows_entries = vec![
        entry("test_a.py::test_x[1-1]", Passed, None),
        entry("test_a.py::test_x[2-3]", Failed, Some("assert 2 == 3")),
        entry("test_a.py::test_s", Skipped, None),
    ];
    // (case, the output, the entries expected)
    let rows: Vec<(&str, &str, Vec<TestEntry>)> = vec![
        ("-v -rA: each row once, the summary's message on the failure", ROWS_VERBOSE, rows_entries.clone()),
        ("the same through colour", ROWS_COLOUR, rows_entries),
        (
            "no -v: only the failure is named",
            ROWS_DEFAULT,
            vec![entry("test_a.py::test_x[2-3]", Failed, Some("assert 2 == 3"))],
        ),
        ("-q passing: no test named", PASS_QUIET, vec![]),
        (
            "the plain form with the added -v: every test named",
            PLAIN_REPORTED,
            vec![
                entry("test_a.py::test_pass", Passed, None),
                entry("test_a.py::test_fail", Failed, Some("assert 1 == 2")),
                entry("test_a.py::test_skip", Skipped, None),
                entry("test_a.py::test_known", Skipped, None),
            ],
        ),
        ("a skip's summary line has no node id", SKIP_VERBOSE, vec![entry("test_a.py::test_s", Skipped, None)]),
        ("xfail is skipped", XFAIL_VERBOSE, vec![entry("test_a.py::test_known", Skipped, None)]),
        (
            "an xfail beside a pass",
            XFAIL_BESIDE_PASS,
            vec![entry("test_a.py::test_pass", Passed, None), entry("test_a.py::test_known", Skipped, None)],
        ),
        (
            "setup error failed, xpass passed",
            SETUP_ERROR_VERBOSE,
            vec![
                entry("test_a.py::test_e", Failed, Some("RuntimeError: fixture broke")),
                entry("test_a.py::test_ok", Passed, None),
                entry("test_a.py::test_xp", Passed, None),
            ],
        ),
        (
            "a teardown error after a pass is one failed entry",
            TEARDOWN_ERROR_VERBOSE,
            vec![entry("test_a.py::test_t", Failed, Some("RuntimeError: teardown broke"))],
        ),
        ("a collection error is not an entry", COLLECTION_ERROR, vec![]),
        (
            "collection errors beside a passing test",
            COLLECTION_ERRORS_CONTINUED,
            vec![entry("test_ok.py::test_ok", Passed, None)],
        ),
        (
            "xdist's worker prefix, with and without the percentage",
            "[gw0] [ 50%] PASSED test_a.py::test_x[1-1] \n[gw1] FAILED test_a.py::test_x[2-3] \n",
            vec![entry("test_a.py::test_x[1-1]", Passed, None), entry("test_a.py::test_x[2-3]", Failed, None)],
        ),
        (
            "a row id with a space",
            "test_a.py::test_x[a b] PASSED                                           [100%]\n",
            vec![entry("test_a.py::test_x[a b]", Passed, None)],
        ),
        ("a status word in prose", "FAILED to connect: db::main\nnothing PASSED here\n", vec![]),
        (
            "-v reruns: a rerun that passes is flaky, one that fails again is failed",
            RERUN_VERBOSE,
            vec![
                TestEntry { flaky: true, ..entry("test_r.py::test_flaky", Passed, None) },
                entry("test_r.py::test_broken", Failed, Some("assert False")),
            ],
        ),
        (
            "-rR reruns: a rerun no line fails is flaky",
            RERUN_SUMMARY,
            vec![
                TestEntry { flaky: true, ..entry("test_r.py::test_flaky", Passed, None) },
                entry("test_r.py::test_broken", Failed, Some("assert False")),
            ],
        ),
    ];
    for (case, output, expected) in rows {
        assert_eq!(read_tests(&RunLog::text(output)), expected, "{case}");
    }
}
