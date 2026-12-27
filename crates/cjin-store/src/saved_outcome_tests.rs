// codechi:test zut
use super::saved_outcome;

#[test]
fn classifies_skips_before_saving() {
    let cut = format!("{:x<32768}\n[jin: 5 characters cut]\n{}", "test result: ok. 0 passed; 0 failed; 1 ignored\n", "t".repeat(32_768));
    for (outcome, output, expected) in [
        ("error", cut.as_str(), "skipped"),
        ("pass", "log", "pass"),
        ("error", "the test was skipped when run, so it proves nothing", "skipped"),
        ("error", "log", "error"),
        ("skipped", "", "skipped"),
        ("fail", "the test was skipped when run, so it proves nothing", "fail"),
    ] {
        assert_eq!(saved_outcome(outcome, "rs:a/test/target::a", output), expected, "{outcome}: {output}");
    }
}
