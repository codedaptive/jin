use super::fixtures::{MIXED, MIXED_VERBOSE, PARALLEL, SKIPS};
use super::read_times::read_times;
use crate::text::RunLog;

const LINUX: &str = "Test Case 'XCLib.testTwice' started at 2026-11-21 14:22:39.244\n\
Test Case 'XCLib.testTwice' passed (0.002 seconds)\n\
Test Case 'XCLib.testBad' failed (0.25 seconds)\n\
Test Case 'XCLib.testLater' skipped (0.001 seconds)\n\
\t Executed 3 tests, with 1 test skipped and 1 failure (0 unexpected) in 0.253 (0.260) seconds\n\
◇ Test plain() started.\n\
✔ Test plain() passed after 0.004 seconds.\n\
✘ Test meet(s:) with 1 test case failed after 0.001 seconds with 1 issue.\n\
✘ Test bad() failed after 1.5 seconds with 2 issues.\n\
✘ Test bad() recorded an issue at Bad.swift:2:5: Expectation failed\n\
↪ Test later() skipped.\n";

type Row<'a> = (&'a str, &'a str, Vec<(&'a str, f64)>);

#[test]
fn read_times_gives_each_ended_tests_seconds_in_order() {
    let rows: [Row; 5] = [
        (
            "mixed",
            MIXED,
            vec![
                ("ArithTests.XCArithTests/testAddFails", 0.958),
                ("ArithTests.XCArithTests/testAddPasses", 0.0),
                ("\"Adds wrongly\"", 0.001),
                ("addPasses()", 0.001),
            ],
        ),
        (
            "mixed verbose",
            MIXED_VERBOSE,
            vec![
                ("ArithTests.XCArithTests/testAddFails", 0.319),
                ("ArithTests.XCArithTests/testAddPasses", 0.0),
                ("addFails()", 0.001),
                ("addPasses()", 0.001),
            ],
        ),
        (
            "parallel",
            PARALLEL,
            vec![
                ("ArithTests.XCArithTests/testAddFails", 0.458),
                ("addPasses()", 0.001),
                ("\"Adds wrongly\"", 0.001),
            ],
        ),
        ("skips", SKIPS, vec![]),
        ("linux", LINUX, vec![("XCLib/testTwice", 0.002), ("XCLib/testBad", 0.25), ("plain()", 0.004), ("bad()", 1.5)]),
    ];
    for (label, text, expected) in rows {
        let got: Vec<(String, f64)> =
            read_times(&RunLog::text(text)).into_iter().map(|time| (time.name, time.seconds)).collect();
        let expected: Vec<(String, f64)> = expected.into_iter().map(|(name, s)| (name.to_string(), s)).collect();
        assert_eq!(got, expected, "{label}");
    }
}
