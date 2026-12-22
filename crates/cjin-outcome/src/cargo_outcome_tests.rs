// codechi:test zut
use super::cargo_outcome;

#[test]
fn own_output_before_the_status_keeps_libtests_word() {
    let summary = "\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out\n";
    let failed = "\n\nfailures:\n\n---- t stdout ----\nok\n\nfailures:\n    t\n\ntest result: FAILED. 0 passed; 1 failed\n";
    let mut failures = Vec::new();
    for (row, code, output, want) in [
        ("helper killed before it printed, then ok", Some(0), "running 1 test\ntest t ... \nrunning 1 test\nok\n\n\
            test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.07s\n".into(), "pass"),
        ("helper killed before it printed, then FAILED", Some(101),
            format!("running 1 test\ntest t ... \nrunning 1 test\nFAILED{failed}"), "fail"),
        ("helper killed after its own line, then ok", Some(0), "running 1 test\ntest t ... \nrunning 1 test\ntest c ... \nok\n\n\
            test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.07s\n".into(), "pass"),
        ("helper killed after its own line, then FAILED", Some(101),
            format!("running 1 test\ntest t ... \nrunning 1 test\ntest c ... \nFAILED{failed}"), "fail"),
        ("helper killed after a finished test, then ok", Some(0),
            "running 1 test\ntest t ... \nrunning 2 tests\ntest c1 ... ok\ntest c2 ... \nok\n\n\
            test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.07s\n".into(), "pass"),
        ("helper killed after a finished test, then FAILED", Some(101),
            format!("running 1 test\ntest t ... \nrunning 2 tests\ntest c1 ... ok\ntest c2 ... \nFAILED{failed}"), "fail"),
        ("helper killed after printing a plain line, then ok", Some(0), "running 1 test\ntest t ... \nrunning 1 test\nhello\nok\n\n\
            test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.07s\n".into(), "pass"),
        ("helper killed after printing a plain line, then FAILED", Some(101),
            format!("running 1 test\ntest t ... \nrunning 1 test\nhello\nFAILED{failed}"), "fail"),
        ("finished helper with a plain line, then ok", Some(0),
            format!("running 1 test\ntest t ... \nrunning 1 test\ntest c ... slot acquired\nFAILED\n\n\
                test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\nok{summary}"), "pass"),
        ("finished helper with its own line, then ok", Some(0),
            format!("running 1 test\ntest t ... \nrunning 1 test\ntest c ... \nFAILED\n\n\
                test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out\nok{summary}"), "pass"),
        ("status glued mid-entry ok", Some(0), format!("\nrunning 1 test\ntest t ... line1\nprintok{summary}"), "pass"),
        ("status glued mid-entry FAILED", Some(101), format!("\nrunning 1 test\ntest t ... line1\nprintFAILED{failed}"), "fail"),
        ("judge suffix status", Some(0), format!("\nrunning 1 test\ntest t ... ok\nxFAILED{summary}"), "pass"),
        ("bare ignored status", Some(0), "\nrunning 1 test\ntest t ... \nignored\n\ntest result: ok. 0 passed; 0 failed; 1 ignored; 0 measured; 0 filtered out\n".into(), "skipped"),
        ("indented ok status", Some(0), format!("\nrunning 1 test\ntest t ... a\n   ok{summary}"), "pass"),
        ("own line then ok", Some(0), format!("\nrunning 1 test\ntest t ... skipped: needs git\nok{summary}"), "pass"),
        ("own text then ok, same line", Some(0), format!("\nrunning 1 test\ntest t ... skipped: needs gitok{summary}"), "pass"),
        ("own lines then ok", Some(0), format!("\nrunning 1 test\ntest t ... a\n\nskipped: b\nok{summary}"), "pass"),
        ("own line then FAILED", Some(101), format!("\nrunning 1 test\ntest t ... skipped: needs git\nFAILED{failed}"), "fail"),
        ("own ok line then FAILED", Some(101), format!("\nrunning 1 test\ntest t ... x\nok\nFAILED{failed}"), "fail"),
        ("own text then FAILED, same line", Some(101), format!("\nrunning 1 test\ntest t ... skipped: xFAILED{failed}"), "fail"),
        ("own line and no status", Some(0), format!("\nrunning 1 test\ntest t ... skipped: needs git\n{summary}"), "error"),
        ("own ignored line then ok", Some(0), format!("\nrunning 1 test\ntest t ... ignored\nok{summary}"), "pass"),
        ("own ok line then FAILED, same word", Some(101), format!("\nrunning 1 test\ntest t ... ok\nFAILED{failed}"), "fail"),
        ("own line ending ok, output cut", Some(0), "\nrunning 1 test\ntest t ... skipped: x\nall ok\n".into(), "error"),
        ("own ok line then own running line, no status", Some(0), "\nrunning 1 test\ntest t ... x ok\nrunning check\n".into(), "error"),
        ("own ok line then own failures line, no summary", Some(0), "\nrunning 1 test\ntest t ... x ok\nfailures:\n".into(), "error"),
        ("own ok line, summary disagrees", Some(0), "\nrunning 1 test\ntest t ... x ok\nfailures:\n\ntest result: ok. 2 passed".into(), "error"),
        ("own line and no status, stopped", None, "\nrunning 1 test\ntest t ... skipped: needs git\n".into(), "error"),
        ("cli problem_tests transcript", Some(0), "running 1 test\ntest t ... finding: finding\n0 tests: 0 answered, 0 ran, \
            0 remaining. exit 1\nran fail  0.00s py:test_a.py::test_a\nrefused: fault\nok\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 52 filtered out".into(), "pass"),
        ("own line then ok, exit 101", Some(101), format!("\nrunning 1 test\ntest t ... skipped: x\nok{summary}"), "error"),
    ] {
        let (outcome, why) = cargo_outcome(code, &output, "t");
        if outcome != want || why.is_empty() != (want != "error") {
            failures.push(format!("{row}: got outcome {outcome:?}, why {why:?}; expected outcome {want:?}, why {}", if want == "error" { "nonempty" } else { "empty" }));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
