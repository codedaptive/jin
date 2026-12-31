use crate::decided_outcome;

#[test]
fn only_errors_with_whole_output_showing_a_skip_change() {
    let skip = "the test was skipped when run";
    for (outcome, output, expected) in [
        ("error", skip, "skipped"),
        ("error", "test result: ok. 0 passed; 0 failed; 1 ignored", "skipped"),
        ("error", "test result: ok. 1 passed; 0 failed; 1 ignored\n\
                   test result: ok. 0 passed; 0 failed; 1 ignored", "error"),
        ("error", "log", "error"),
        ("fail", skip, "fail"),
        ("pass", skip, "pass"),
        ("skipped", "log", "skipped"),
    ] {
        assert_eq!(decided_outcome(outcome, output), expected, "{outcome}: {output}");
    }
}
