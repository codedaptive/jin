// codechi:test zut
use super::cargo_outcome;

#[test]
fn own_output_before_the_status_keeps_libtests_word() {
    let summary = "\n\ntest result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 2 filtered out\n";
    let failed = "\n\nfailures:\n\n---- t stdout ----\nok\n\nfailures:\n    t\n\ntest result: FAILED. 0 passed; 1 failed\n";
    let rows = [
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
    ];
    let mismatches = [
        ("own summary copy, then libtest FAILED", Some(101),
         format!("\nrunning 1 test\ntest t ... x ok\ntest result: ok. 1 passed; 0 failed; 0 ignored\nFAILED{failed}"),
         "error", &["0 passed", "1 failed", "1 passed", "0 failed", "101"][..]),
        ("every entry ok, exit 101", Some(101), format!("\nrunning 1 test\ntest t ... ok{summary}"),
         "error", &["1 passed", "0 failed", "1 passed", "0 failed", "101"]),
    ];
    let mut failures = Vec::new();
    for (row, code, output, want, tokens) in rows.into_iter().map(|(r, c, o, w)| (r, c, o, w, &[][..])).chain(mismatches) {
        let (outcome, why) = cargo_outcome(code, &output, "t");
        assert_eq!(outcome, want, "{row}: {why}");
        assert_eq!(why.is_empty(), want != "error", "{row}: {why}");
        let mut rest = why.clone();
        for token in tokens {
            if !rest.contains(token) {
                failures.push(format!("{row}: missing {token} in {why}"));
                break;
            }
            rest = rest.replacen(token, "", 1);
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
