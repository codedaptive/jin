// codechi:test zut
use cjin_outcome::*;
#[test]
fn pytest_requires_one_consistent_verdict() {
    let banner = "============================== 1 skipped in 0.01s ==============================";
    let mut failures = 0;
    for (code, output, want) in [
        (0, "1 passed in 1s", "pass"),
        (1, "1 failed in 1s", "fail"),
        (0, "1 xfailed in 0.01s", "pass"),
        (0, "1 xpassed in 0.01s", "pass"),
        (0, "2 xfailed in 0.01s", "pass"),
        (0, "1 deselected, 2 xfailed in 0.04s", "pass"),
        (0, "1 xfailed, 1 xpassed in 0.01s", "pass"),
        (0, "3 xfailed in 0.01s", "error"),
        (0, "2 xpassed in 0.01s", "error"),
        (0, "2 xfailed, 1 passed in 0.01s", "error"),
        (1, "2 xfailed in 0.01s", "error"),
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
        if std::panic::catch_unwind(|| {
            let (outcome, why) = pytest_outcome(Some(code), output);
            assert_eq!(outcome, want, "{output}");
            if want == "skipped" { assert_eq!(why, "", "{output}"); }
        }).is_err() {
            failures += 1;
        }
    }
    assert_eq!(failures, 0, "pytest summary cases failed");
    let (_, why) = pytest_outcome(Some(0), "1 passed, 1 skipped in 0.01s");
    assert!(why.contains("did not run exactly one test"), "{why}");
}
#[test]
fn cargo_requires_exact_name_count_and_exit() {
    let pass = "test one ... ok\ntest result: ok. 1 passed; 0 failed";
    let rows = [
        ("pass", Some(0), pass, "one", "pass"),
        ("wrong name", Some(0), pass, "two", "error"),
        ("unfinished", None, pass, "one", "error"),
        ("ok with exit 101", Some(101), pass, "one", "error"),
        ("FAILED with exit 0", Some(0), "test one ... FAILED\ntest result: FAILED. 1 failed", "one", "error"),
        ("ignored with exit 101", Some(101), "test one ... ignored\ntest result: ok. 0 passed; 0 failed; 1 ignored", "one", "error"),
        ("duplicate", Some(0), "test one ... ok\ntest one ... ok\ntest result: ok. 2 passed; 0 failed", "one", "error"),
        ("failed", Some(101), "test one ... FAILED\ntest result: FAILED. 1 failed", "one", "fail"),
        ("ignored", Some(0), "\nrunning 1 test\ntest one ... ignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out; finished in 0.00s\n\n", "one", "skipped"),
        ("helper transcript", Some(0), "running 1 test\nrunning 2 tests\ntest inner_a ... ok\ntest inner_b ... FAILED\ntest result: FAILED. 1 passed; 1 failed; 0 ignored\ntest one ... ok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored", "one", "pass"),
        ("both", Some(0), "test one ... ok\ntest result: ok. 1 passed; 0 failed; 1 ignored", "one", "pass"),
        ("none", Some(0), "test other ... ok\ntest result: ok. 1 passed; 0 failed", "one", "error"),
        ("ignored with reason", Some(0), "test one ... ignored, needs network\ntest result: ok. 0 passed; 0 failed; 1 ignored", "one", "skipped"),
    ];
    let mut failures = Vec::new();
    for (case, code, output, name, want) in rows {
        let (outcome, why) = cargo_outcome(code, output, name);
        if outcome != want || (want != "error" && !why.is_empty()) {
            failures.push(format!("{case}: got ({outcome:?}, {why:?}), expected {want:?}{}", if want == "error" { "" } else { " with empty text" }));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
