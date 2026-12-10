use super::json_entries_tests::entry;
use super::plain_entries::plain_entries;
use crate::TestOutcome::{Failed, Passed, Skipped};
use crate::TestEntry;

/// `go test -v ./table` recorded with go 1.27.3: the run `TABLE_JSON` records, without `-json`.
pub(crate) const TABLE_V: &str = concat!(
    "=== RUN   TestPass\n",
    "--- PASS: TestPass (0.00s)\n",
    "=== RUN   TestFail\n",
    "    t_test.go:6: want 2, got 3\n",
    "--- FAIL: TestFail (0.00s)\n",
    "=== RUN   TestSkip\n",
    "    t_test.go:7: not here\n",
    "--- SKIP: TestSkip (0.00s)\n",
    "=== RUN   TestTable\n",
    "=== RUN   TestTable/case_1\n",
    "=== RUN   TestTable/case_2\n",
    "    t_test.go:12: bad row\n",
    "--- FAIL: TestTable (0.00s)\n",
    "    --- PASS: TestTable/case_1 (0.00s)\n",
    "    --- FAIL: TestTable/case_2 (0.00s)\n",
    "FAIL\n",
    "FAIL\texample.com/m/table\t0.106s\n",
    "FAIL\n",
);

/// `go test ./table`, without `-v`: only the failures print.
pub(crate) const TABLE_PLAIN: &str = concat!(
    "--- FAIL: TestFail (0.00s)\n",
    "    t_test.go:6: want 2, got 3\n",
    "--- FAIL: TestTable (0.00s)\n",
    "    --- FAIL: TestTable/case_2 (0.00s)\n",
    "        t_test.go:12: bad row\n",
    "FAIL\n",
    "FAIL\texample.com/m/table\t0.087s\n",
    "FAIL\n",
);

/// The panicking test of `go test -v ./...`, between two other packages' lines; stack trimmed.
const PANIC_V: &str = concat!(
    "ok  \texample.com/m/ok\t0.291s\n",
    "=== RUN   TestP\n",
    "--- FAIL: TestP (0.00s)\n",
    "panic: assignment to entry in nil map [recovered, repanicked]\n",
    "\n",
    "goroutine 6 [running]:\n",
    "testing.tRunner.func1.2({0x104afe7c0, 0x104b39120})\n",
    "\t/opt/homebrew/Cellar/go/1.27.3/libexec/src/testing/testing.go:2125 +0x1a0\n",
    "\t/tmp/gorec.pEbK/panics/p_test.go:3 +0x34\n",
    "FAIL\texample.com/m/panics\t0.221s\n",
    "=== RUN   TestS\n",
);

const SKIPPED_V: &str = concat!(
    "=== RUN   TestS\n",
    "    s_test.go:3: no\n",
    "--- SKIP: TestS (0.00s)\n",
    "PASS\n",
    "ok  \texample.com/m/skipped\t(cached)\n",
);

const NOTESTS_PLAIN: &str = "?   \texample.com/m/notests\t[no test files]\n";

#[test]
fn plain_entries_reads_each_result_line_with_a_failures_detail() {
    let bad_row = entry("TestTable/case_2", Failed, Some("t_test.go:12"), Some("bad row"));
    let rows: [(&str, Vec<TestEntry>); 6] = [
        (
            TABLE_V,
            vec![
                entry("TestPass", Passed, None, None),
                entry("TestFail", Failed, Some("t_test.go:6"), Some("want 2, got 3")),
                entry("TestSkip", Skipped, None, None),
                entry("TestTable", Failed, Some("t_test.go:12"), Some("bad row")),
                entry("TestTable/case_1", Passed, None, None),
                bad_row.clone(),
            ],
        ),
        (
            TABLE_PLAIN,
            vec![
                entry("TestFail", Failed, Some("t_test.go:6"), Some("want 2, got 3")),
                entry("TestTable", Failed, Some("t_test.go:12"), Some("bad row")),
                bad_row,
            ],
        ),
        (PANIC_V, vec![entry("TestP", Failed, None, Some("assignment to entry in nil map [recovered, repanicked]"))]),
        (
            "--- FAIL: TestA (0.00s)\n--- FAIL: TestB (0.00s)\n    b_test.go:5: boom\nFAIL\n",
            vec![entry("TestA", Failed, None, None), entry("TestB", Failed, Some("b_test.go:5"), Some("boom"))],
        ),
        (SKIPPED_V, vec![entry("TestS", Skipped, None, None)]),
        (NOTESTS_PLAIN, vec![]),
    ];
    for (text, expected) in rows {
        assert_eq!(plain_entries(text.lines().map(str::to_string)), expected, "text: {text}");
    }
}
