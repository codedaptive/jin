use receipts::Verdict;

use super::{exited_verdict_test_outcome::outcome, exited_verdict_test_read::read};
use super::reader::Reader;
use crate::{TestEntry, TestOutcome};

const CARGO_BACKSLASH_PANIC: &str = "\nrunning 1 test\ntest tests::subtracts ... FAILED\n\nfailures:\n\n\
---- tests::subtracts stdout ----\nthread 'tests::subtracts' panicked at src\\lib.rs:5:9:\n\
cannot open C:\\tmp\\x\n\nfailures:\n    tests::subtracts\n\n\
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";

const NEXTEST_BACKSLASH_RETRIED: &str = "    TRY 1 FAIL [   0.003s] k tests::flaky\n\
--- TRY 1 STDERR:        k tests::flaky ---\nthread 'tests::flaky' panicked at src\\lib.rs:7:9:\nboom\n\n\
       RETRY 2/3 [         ] k tests::flaky\n    TRY 2 PASS [   0.002s] k tests::flaky\n";

#[test]
fn slashes_turn_each_backslash_in_an_entrys_place_into_a_slash() {
    let failed = |place: &str| TestEntry {
        place: Some(place.to_string()),
        message: Some(r"cannot open C:\tmp\x".to_string()),
        ..TestEntry::new("tests::subtracts", TestOutcome::Failed)
    };
    let flaky = TestEntry {
        place: Some("src/lib.rs:7:9".to_string()),
        message: Some("boom".to_string()),
        flaky: true,
        ..TestEntry::new("tests::flaky", TestOutcome::Passed)
    };
    let rows = [
        (
            "cargo, slashes",
            read(Reader::Cargo, None, 101, CARGO_BACKSLASH_PANIC, None, true),
            (outcome(Verdict::Failed, "", 101), vec![failed("src/lib.rs:5:9")]),
        ),
        (
            "cargo, no slashes",
            read(Reader::Cargo, None, 101, CARGO_BACKSLASH_PANIC, None, false),
            (outcome(Verdict::Failed, "", 101), vec![failed(r"src\lib.rs:5:9")]),
        ),
        (
            "a command counted by cargo, slashes",
            read(Reader::Command, Some(Reader::Cargo), 101, CARGO_BACKSLASH_PANIC, None, true),
            (outcome(Verdict::Failed, "", 101), vec![failed("src/lib.rs:5:9")]),
        ),
        (
            "a flaky entry keeps its first try's place, slashes",
            read(Reader::Cargo, None, 0, NEXTEST_BACKSLASH_RETRIED, None, true),
            (outcome(Verdict::Flaky, "flaky: tests::flaky", 0), vec![flaky]),
        ),
    ];
    for (case, got, expected) in rows {
        assert_eq!(got, expected, "{case}");
    }
}
