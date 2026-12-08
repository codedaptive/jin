use super::fixtures::*;
use super::read_tests;
use crate::text::RunLog;
use crate::{TestEntry, TestOutcome};

use TestOutcome::{Failed, Passed, Skipped};

/// An entry as a row writes it: name, outcome, and a failure's place and message.
type Row<'a> = (&'a str, TestOutcome, Option<(&'a str, &'a str)>);

const XC_FAILS: Row = (
    "ArithTests.XCArithTests/testAddFails",
    Failed,
    Some((
        "/private/tmp/tensile-swift-capture.JF7S/ok/Tests/ArithTests/XCArithTests.swift:5",
        "XCTAssertEqual failed: (\"3\") is not equal to (\"4\")",
    )),
);
const XC_PASSES: Row = ("ArithTests.XCArithTests/testAddPasses", Passed, None);
const XC_SKIPPED: Row = ("ArithTests.XCArithTests/testSkipped", Skipped, None);
const ADD_FAILS: (&str, &str) = ("STArithTests.swift:5:45", "Expectation failed: add(2, 2) == 5");
const EVEN_FAILS: (&str, &str) = ("STArithTests.swift:7:53", "Expectation failed: isEven(n)");

/// Linux's XCTest form, `Class.test`, with its failure line.
const LINUX_XCTEST: &str = "Test Case 'XCLib.testTwice' started at 2026-11-21 14:22:39.244\n\
Test Case 'XCLib.testTwice' passed (0.002 seconds)\n\
Test Case 'XCLib.testBad' started at 2026-11-21 14:22:39.246\n\
/src/Tests/LibTests/XC.swift:7: error: XCLib.testBad : XCTAssertTrue failed\n\
Test Case 'XCLib.testBad' failed (0.003 seconds)\n";

/// Linux's Swift Testing glyphs, a one-row function, ` at ` inside an argument and a message, and a row whose
/// function never ended.
const LINUX_TESTING: &str = "◇ Test run started.\n\
↳ Testing Library Version: 6.0.3\n\
◇ Test plain() started.\n\
✔ Test plain() passed after 0.001 seconds.\n\
◇ Test case passing 1 argument s → \"meet at 9\" to meet(s:) started.\n\
✘ Test meet(s:) recorded an issue with 1 argument s → \"meet at 9\" at Meet.swift:2:5: Expectation failed: n at 9\n\
↳ Test s → \"meet at 9\"\n\
✘ Test meet(s:) with 1 test case failed after 0.001 seconds with 1 issue.\n\
◇ Test case passing 1 argument n → 5 to late(n:) started.\n\
✘ Test run with 2 tests failed after 0.002 seconds with 1 issue.\n";

#[test]
fn reads_one_entry_per_test_and_per_argument_row() {
    let rows: &[(&str, &str, &[Row])] = &[
        ("mixed", MIXED, &[
            XC_FAILS, XC_PASSES, XC_SKIPPED,
            ("skipped()", Skipped, None),
            ("\"Adds wrongly\"", Failed, Some(ADD_FAILS)),
            ("addPasses()", Passed, None),
            ("even(n:) [n → 2]", Passed, None),
            ("even(n:) [n → 3]", Failed, Some(EVEN_FAILS)),
            ("even(n:) [n → 4]", Passed, None),
        ]),
        ("mixed verbose", MIXED_VERBOSE, &[
            XC_FAILS, XC_PASSES, XC_SKIPPED,
            ("skipped()", Skipped, None),
            ("even(n:) [n → 2 (Swift.Int)]", Passed, None),
            ("even(n:) [n → 4 (Swift.Int)]", Passed, None),
            ("addFails()", Failed, Some(ADD_FAILS)),
            ("addPasses()", Passed, None),
            ("even(n:) [n → 3 (Swift.Int)]", Failed, Some(EVEN_FAILS)),
        ]),
        ("build failed", BUILD_FAILED, &[]),
        ("pass", PASS, &[
            ("LibTests.XCLib/testTwice", Passed, None),
            ("doubles(n:) [n → 1]", Passed, None),
            ("doubles(n:) [n → 2]", Passed, None),
            ("plain()", Passed, None),
        ]),
        ("pass verbose", PASS_VERBOSE, &[
            ("LibTests.XCLib/testTwice", Passed, None),
            ("doubles(n:) [n → 1 (Swift.Int)]", Passed, None),
            ("doubles(n:) [n → 2 (Swift.Int)]", Passed, None),
            ("plain()", Passed, None),
        ]),
        ("skips", SKIPS, &[("LibTests.XCSkip/testLater", Skipped, None), ("later()", Skipped, None)]),
        ("empty", EMPTY, &[]),
        ("parallel: no entry from progress lines", PARALLEL, &[
            XC_FAILS,
            ("skipped()", Skipped, None),
            ("addPasses()", Passed, None),
            ("\"Adds wrongly\"", Failed, Some(ADD_FAILS)),
            ("even(n:) [n → 2]", Passed, None),
            ("even(n:) [n → 3]", Failed, Some(EVEN_FAILS)),
            ("even(n:) [n → 4]", Passed, None),
        ]),
        ("parallel pass", PARALLEL_PASS, &[
            ("plain()", Passed, None),
            ("doubles(n:) [n → 1]", Passed, None),
            ("doubles(n:) [n → 2]", Passed, None),
        ]),
        ("no filter match", FILTER_NO_MATCH, &[]),
        ("linux xctest", LINUX_XCTEST, &[
            ("XCLib/testTwice", Passed, None),
            ("XCLib/testBad", Failed, Some(("/src/Tests/LibTests/XC.swift:7", "XCTAssertTrue failed"))),
        ]),
        ("linux swift testing", LINUX_TESTING, &[
            ("plain()", Passed, None),
            ("meet(s:) [s → \"meet at 9\"]", Failed, Some(("Meet.swift:2:5", "Expectation failed: n at 9"))),
        ]),
    ];
    for (label, output, expected) in rows {
        let expected: Vec<TestEntry> = expected.iter().map(entry).collect();
        assert_eq!(read_tests(&RunLog::text(output)), expected, "{label}");
    }
}

fn entry((name, outcome, failure): &Row) -> TestEntry {
    let mut entry = TestEntry::new(*name, *outcome);
    entry.place = failure.map(|(place, _)| place.to_string());
    entry.message = failure.map(|(_, message)| message.to_string());
    entry
}
