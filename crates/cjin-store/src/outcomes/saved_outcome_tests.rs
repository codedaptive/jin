// codechi:test zut
use super::saved_outcome;

#[test]
fn classifies_skips_before_saving() {
    let cut = format!("{:x<32768}\n[jin: 5 characters cut]\n{}", "the runner did not run exactly one test: test result: ok. 0 passed; 0 failed; 1 ignored\n", "t".repeat(32_768));
    for (kind, outcome, output, expected) in [
        (Some("cargo"), "error", cut.as_str(), "skipped"),
        (None, "error", cut.as_str(), "error"),
        (None, "pass", "log", "pass"),
        (Some("swift"), "error", "the test was skipped when run, so it proves nothing", "skipped"),
        (None, "error", "log", "error"),
        (None, "skipped", "", "skipped"),
        (Some("swift"), "fail", "the test was skipped when run, so it proves nothing", "fail"),
    ] {
        assert_eq!(saved_outcome(kind, outcome, "rs:a/test/target::a", output), expected, "{outcome}: {output}");
    }
}
