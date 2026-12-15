// codechi:test zut
use cjin_outcome::*;
#[test]
fn pytest_requires_one_consistent_verdict() {
    for (code, line, want) in [
        (0, "1 passed", "pass"),
        (1, "1 failed", "fail"),
        (0, "1 skipped", "error"),
        (0, "2 passed", "error"),
        (0, "1 failed", "error"),
        (1, "1 error", "error"),
    ] {
        assert_eq!(pytest_outcome(Some(code), &format!("{line} in 1s")).0, want);
    }
}
#[test]
fn cargo_requires_exact_name_count_and_exit() {
    let pass = "test one ... ok\ntest result: ok. 1 passed; 0 failed";
    assert_eq!(cargo_outcome(Some(0), pass, "one").0, "pass");
    assert_eq!(cargo_outcome(Some(0), pass, "two").0, "error");
    assert_eq!(cargo_outcome(None, pass, "one").0, "error");
    assert_eq!(cargo_outcome(Some(0), &format!("{pass}\n{pass}"), "one").0, "error");
    assert_eq!(cargo_outcome(Some(101), "test one ... FAILED\ntest result: FAILED. 1 failed", "one").0, "fail");
}
