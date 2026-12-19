// codechi:test zut
use cjin_outcome::*;
#[test]
fn pytest_requires_one_consistent_verdict() {
    let banner = "============================== 1 skipped in 0.01s ==============================";
    for (code, output, want) in [
        (0, "1 passed in 1s", "pass"),
        (1, "1 failed in 1s", "fail"),
        (0, "1 xfailed in 0.01s", "pass"),
        (0, "1 xpassed in 0.01s", "pass"),
        (0, "1 xfailed, 1 passed in 0.01s", "error"),
        (0, "1 xpassed, 1 passed in 0.01s", "error"),
        (1, "1 xfailed in 0.01s", "error"),
        (0, "x                                                                        [100%]\n1 xfailed in 0.01s\n", "pass"),
        (0, "1 skipped in 0.01s", "skipped"),
        (0, banner, "skipped"),
        (0, "s                                                                        [100%]\n1 skipped in 0.01s\n", "skipped"),
        (0, "1 passed, 1 skipped in 0.01s", "error"),
        (0, "2 skipped in 0.01s", "error"),
        (0, "2 passed in 1s", "error"),
        (0, "1 failed in 1s", "error"),
        (1, "1 error in 1s", "error"),
    ] {
        let (outcome, why) = pytest_outcome(Some(code), output);
        assert_eq!(outcome, want, "{output}");
        if want == "skipped" { assert_eq!(why, "", "{output}"); }
    }
    let (_, why) = pytest_outcome(Some(0), "1 passed, 1 skipped in 0.01s");
    assert!(why.contains("did not run exactly one test"), "{why}");
}
#[test]
fn cargo_requires_exact_name_count_and_exit() {
    let pass = "test one ... ok\ntest result: ok. 1 passed; 0 failed";
    assert_eq!(cargo_outcome(Some(0), pass, "one").0, "pass");
    assert_eq!(cargo_outcome(Some(0), pass, "two").0, "error");
    assert_eq!(cargo_outcome(None, pass, "one").0, "error");
    assert_eq!(cargo_outcome(Some(0), &format!("{pass}\n{pass}"), "one").0, "error");
    assert_eq!(cargo_outcome(Some(101), "test one ... FAILED\ntest result: FAILED. 1 failed", "one").0, "fail");
    let ignored = "\nrunning 1 test\ntest one ... ignored\n\n\
                   test result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n";
    assert_eq!(cargo_outcome(Some(0), ignored, "one"), ("skipped".into(), String::new()));
    let both = "test one ... ok\ntest result: ok. 1 passed; 0 failed; 1 ignored";
    let (outcome, why) = cargo_outcome(Some(0), both, "one");
    assert_eq!(outcome, "error");
    assert!(why.contains("did not run exactly one test"), "{why}");
}
