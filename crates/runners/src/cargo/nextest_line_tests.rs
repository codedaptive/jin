use super::nextest_line::nextest_line;
use crate::TestOutcome::{Failed, Passed, Skipped};

#[test]
fn reads_nextest_status_lines() {
    for (label, line, expected) in [
        (
            "pass",
            "        PASS [   0.004s] adder tests::adds",
            Some(("adder".into(), "tests::adds".into(), Passed, false)),
        ),
        (
            "failed retry",
            "    TRY 2 FAIL [   0.003s] k tests::flaky",
            Some(("k".into(), "tests::flaky".into(), Failed, false)),
        ),
        (
            "flaky pass",
            "   FLAKY 2/3 [   0.002s] k tests::flaky",
            Some(("k".into(), "tests::flaky".into(), Passed, true)),
        ),
        (
            "signal",
            "     SIGSEGV [   0.010s] adder tests::crashes",
            Some(("adder".into(), "tests::crashes".into(), Failed, false)),
        ),
        (
            "skip",
            "        SKIP [         ] adder::integration it_is_ignored",
            Some(("adder::integration".into(), "it_is_ignored".into(), Skipped, false)),
        ),
        ("progress", "       START [         ] adder tests::adds", None),
        ("missing time brackets", "PASS the salt", None),
    ] {
        assert_eq!(nextest_line(line), expected, "{label}");
    }
}
