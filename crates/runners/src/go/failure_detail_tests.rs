use super::failure_detail::FailureDetail;

type Detail = (Option<String>, Option<String>);

fn some(text: &str) -> Option<String> {
    Some(text.to_string())
}

#[test]
fn failure_detail_reads_the_first_go_line_else_the_panic() {
    let rows: [(&[&str], Detail); 5] = [
        (
            &["=== RUN   TestFail", "    t_test.go:6: want 2, got 3", "--- FAIL: TestFail (0.00s)"],
            (some("t_test.go:6"), some("want 2, got 3")),
        ),
        (&["        t_test.go:12: bad row", "        t_test.go:13: later"], (some("t_test.go:12"), some("bad row"))),
        (
            &[
                "--- FAIL: TestP (0.00s)",
                "panic: assignment to entry in nil map [recovered, repanicked]",
                "",
                "goroutine 18 [running]:",
                "\t/tmp/gorec.pEbK/panics/p_test.go:3 +0x34",
            ],
            (None, some("assignment to entry in nil map [recovered, repanicked]")),
        ),
        (
            &["=== RUN   TestTable", "--- FAIL: TestTable (0.00s)", "    --- FAIL: TestTable/case_2 (0.00s)"],
            (None, None),
        ),
        (&["broken/b.go:3:23: cannot use \"x\" (untyped string constant) as int value"], (None, None)),
    ];
    for (lines, expected) in rows {
        let mut detail = FailureDetail::default();
        lines.iter().for_each(|line| detail.add(line));
        assert_eq!(detail.found(), expected, "lines: {lines:?}");
    }
}
