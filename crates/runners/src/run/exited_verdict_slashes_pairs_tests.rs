use receipts::Verdict;

use super::{exited_verdict_test_outcome::outcome, exited_verdict_test_read::read};
use super::reader::Reader;
use crate::{TestEntry, TestOutcome};

const CARGO_TWO_BACKSLASH_PANICS: &str = "\nrunning 2 tests\ntest tests::opens ... FAILED\n\
test tests::reads ... FAILED\n\nfailures:\n\n\
---- tests::opens stdout ----\nthread 'tests::opens' panicked at src\\open.rs:3:5:\nno file D:\\a\n\n\
---- tests::reads stdout ----\nthread 'tests::reads' panicked at tests\\read.rs:8:9:\nno file D:\\b\n\n\
failures:\n    tests::opens\n    tests::reads\n\n\
test result: FAILED. 0 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";

const GO_BACKSLASH_FAIL: &str = "=== RUN   TestOpen\n    pkg\\a_test.go:12: want C:\\tmp\\x\n\
--- FAIL: TestOpen (0.00s)\nFAIL\nFAIL\texample.com/m/pkg\t0.087s\nFAIL\n";

const SWIFT_TESTING_BACKSLASH: &str = "◇ Test opens() started.\n\
✘ Test opens() recorded an issue at Tests\\ATests\\a.swift:7:3: Expectation failed: path == \"C:\\x\"\n\
✘ Test opens() failed after 0.001 seconds with 1 issue.\n\
✘ Test run with 1 test failed after 0.001 seconds with 1 issue.\n";

const XCTEST_BACKSLASH: &str = "Test Case 'ATests.testOpens' started at 2026-11-21 14:22:39.246\n\
Tests\\ATests\\a.swift:7: error: ATests.testOpens : XCTAssertEqual failed: (\"C:\\x\")\n\
Test Case 'ATests.testOpens' failed (0.003 seconds)\n\
Executed 1 test, with 1 failure (0 unexpected) in 0.003 (0.003) seconds\n";

const VITEST_BACKSLASH: &str = "\n⎯⎯⎯⎯⎯⎯⎯ Failed Tests 1 ⎯⎯⎯⎯⎯⎯⎯\n\n FAIL  src\\sum.test.ts > sum > opens\n\
AssertionError: expected 'C:\\tmp' to be 'C:\\x'\n ❯ src\\sum.test.ts:4:13\n\n⎯⎯⎯⎯⎯⎯[1/1]⎯\n";

const VITEST_BACKSLASH_FRAME: &str = "\n⎯⎯⎯⎯⎯⎯⎯ Failed Tests 1 ⎯⎯⎯⎯⎯⎯⎯\n\n FAIL  src\\load.test.ts > load > reads\n\
Error: cannot read C:\\app\\config\n ❯ loadAndTransform node_modules\\vite\\dist\\config.js:26062:33\n\n\
⎯⎯⎯⎯⎯⎯[1/1]⎯\n";

const JUNIT_BACKSLASH_FAILURE: &str = "<testsuite tests=\"1\">\
<testcase classname=\"A\" name=\"opens\" file=\"src\\test\\A.java\" line=\"42\">\
<failure message=\"cannot open C:\\tmp\\x\"/></testcase></testsuite>";

const JUNIT_BACKSLASH_FLAKY: &str = "<testsuite tests=\"1\">\
<testcase classname=\"B\" name=\"wobbles\" file=\"src\\test\\B.java\" line=\"9\">\
<flakyFailure message=\"lost C:\\tmp\\y\"/></testcase></testsuite>";

#[test]
fn slashes_turn_each_backslash_in_each_readers_place_into_a_slash() {
    let placed = |name: &str, outcome: TestOutcome, place: &str, message: &str| TestEntry {
        place: Some(place.to_string()),
        message: Some(message.to_string()),
        ..TestEntry::new(name, outcome)
    };
    let fails = |name: &str, place: &str, message: &str| placed(name, TestOutcome::Failed, place, message);
    let swift_testing = |place: &str| vec![fails("opens()", place, r#"Expectation failed: path == "C:\x""#)];
    let xctest = |place: &str| vec![fails("ATests/testOpens", place, r#"XCTAssertEqual failed: ("C:\x")"#)];
    let vitest = |place: &str| {
        vec![fails(r"src\sum.test.ts > sum > opens", place, r"AssertionError: expected 'C:\tmp' to be 'C:\x'")]
    };
    let frame = |place: &str| {
        vec![fails(r"src\load.test.ts > load > reads", place, r"Error: cannot read C:\app\config")]
    };
    let junit_flaky = |place: &str| {
        vec![TestEntry { flaky: true, ..placed("B.wobbles", TestOutcome::Passed, place, r"lost C:\tmp\y") }]
    };
    let cargo_two = |opens: &str, reads: &str| {
        vec![fails("tests::opens", opens, r"no file D:\a"), fails("tests::reads", reads, r"no file D:\b")]
    };
    let pairs = [
        (
            "go",
            Reader::Go,
            1,
            GO_BACKSLASH_FAIL,
            None,
            outcome(Verdict::Failed, "", 1),
            vec![fails("TestOpen", "pkg/a_test.go:12", r"want C:\tmp\x")],
            vec![fails("TestOpen", r"pkg\a_test.go:12", r"want C:\tmp\x")],
        ),
        (
            "swift testing",
            Reader::Swift,
            1,
            SWIFT_TESTING_BACKSLASH,
            None,
            outcome(Verdict::Failed, "", 1),
            swift_testing("Tests/ATests/a.swift:7:3"),
            swift_testing(r"Tests\ATests\a.swift:7:3"),
        ),
        (
            "xctest",
            Reader::Swift,
            1,
            XCTEST_BACKSLASH,
            None,
            outcome(Verdict::Failed, "", 1),
            xctest("Tests/ATests/a.swift:7"),
            xctest(r"Tests\ATests\a.swift:7"),
        ),
        (
            "vitest",
            Reader::Vitest,
            1,
            VITEST_BACKSLASH,
            None,
            outcome(Verdict::Failed, "", 1),
            vitest("src/sum.test.ts:4:13"),
            vitest(r"src\sum.test.ts:4:13"),
        ),
        (
            "vitest, a place after a function name",
            Reader::Vitest,
            1,
            VITEST_BACKSLASH_FRAME,
            None,
            outcome(Verdict::Failed, "", 1),
            frame("loadAndTransform node_modules/vite/dist/config.js:26062:33"),
            frame(r"loadAndTransform node_modules\vite\dist\config.js:26062:33"),
        ),
        (
            "junit failure",
            Reader::Junit,
            1,
            "",
            Some(JUNIT_BACKSLASH_FAILURE),
            outcome(Verdict::Failed, "", 1),
            vec![fails("A.opens", "src/test/A.java:42", r"cannot open C:\tmp\x")],
            vec![fails("A.opens", r"src\test\A.java:42", r"cannot open C:\tmp\x")],
        ),
        (
            "junit flakyFailure",
            Reader::Junit,
            0,
            "",
            Some(JUNIT_BACKSLASH_FLAKY),
            outcome(Verdict::Flaky, "flaky: B.wobbles", 0),
            junit_flaky("src/test/B.java:9"),
            junit_flaky(r"src\test\B.java:9"),
        ),
        (
            "cargo, two failed tests",
            Reader::Cargo,
            101,
            CARGO_TWO_BACKSLASH_PANICS,
            None,
            outcome(Verdict::Failed, "", 101),
            cargo_two("src/open.rs:3:5", "tests/read.rs:8:9"),
            cargo_two(r"src\open.rs:3:5", r"tests\read.rs:8:9"),
        ),
    ];
    for (case, reader, code, output, results, expected, on, off) in pairs {
        assert_eq!(read(reader, None, code, output, results, true), (expected.clone(), on), "{case}, slashes");
        assert_eq!(read(reader, None, code, output, results, false), (expected, off), "{case}, no slashes");
    }
}
