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
        ("a per-test line", "test a::b ... ok", None),
        ("a count outside a summary", "note: 5 passed the lint, 2 failed it", None),
    ];
    for (label, line, expected) in rows {
        assert_eq!(libtest_summary(line), expected, "{label}");
    }
}
