use super::libtest_summary::libtest_summary;

#[test]
fn reads_the_passed_and_failed_counts_of_a_summary_line() {
    let rows = [
        (
            "all counts",
            "test result: FAILED. 3 passed; 1 failed; 2 ignored; 0 measured; 5 filtered out; finished in 0.00s",
            Some((3, 1)),
        ),
        ("indented", "   test result: ok. 43 passed; 0 failed; 0 ignored; 0 measured; 64 filtered out", Some((43, 0))),
        (
            "ignored and filtered are not counted",
            "test result: ok. 0 passed; 0 failed; 7 ignored; 0 measured; 9 filtered out",
            Some((0, 0)),
        ),
        ("prefix only", "test result: ", None),
        ("prefix and status only", "test result: ok.", None),
        ("missing passed count", "test result: FAILED. 2 failed", None),
        ("missing failed count", "test result: ok. 2 passed", Some((2, 0))),
        (
            "split success",
            "ok. 1 passed; 0 failed; 0 ignored; 0 measured; 354 filtered out; finished in 2.41s",
            Some((1, 0)),
        ),
        ("split failure", "  FAILED. 0 passed; 2 failed;", Some((0, 2))),
        (
            "interleaved status",
            "test result: okok. 1 passed; 0 failed; 0 ignored; 0 measured; 354 filtered out; finished in 3.54s",
            Some((1, 0)),
        ),
        ("split without failed count", "ok. 1 passed", None),
        ("status without counts", "ok. done", None),
        ("bare success", "ok", None),
        ("bare failure", "FAILED", None),
        ("a per-test line", "test a::b ... ok", None),
        ("a count outside a summary", "note: 5 passed the lint, 2 failed it", None),
    ];
    for (label, line, expected) in rows {
        assert_eq!(libtest_summary(line), expected, "{label}");
    }
}
