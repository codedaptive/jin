use super::build_errors::build_errors;
use super::json_entries_tests::TABLE_JSON;
use super::plain_entries_tests::TABLE_PLAIN;
use crate::text::RunLog;

/// `go test ./broken` recorded with go 1.27.3: the package does not compile.
pub(crate) const BROKEN_PLAIN: &str = concat!(
    "# example.com/m/broken [example.com/m/broken.test]\n",
    "broken/b.go:3:23: cannot use \"x\" (untyped string constant) as int value in return statement\n",
    "FAIL\texample.com/m/broken [build failed]\n",
    "FAIL\n",
);

/// `go test -json ./broken`: the same failed build as events.
pub(crate) const BROKEN_JSON: &str = concat!(
    r##"{"ImportPath":"example.com/m/broken [example.com/m/broken.test]","Action":"build-output","##,
    r##""Output":"# example.com/m/broken [example.com/m/broken.test]\n"}"##, "\n",
    r##"{"ImportPath":"example.com/m/broken [example.com/m/broken.test]","Action":"build-output","##,
    r##""Output":"broken/b.go:3:23: cannot use \"x\" (untyped string constant) as int value in return statement\n"}"##,
    "\n",
    r##"{"ImportPath":"example.com/m/broken [example.com/m/broken.test]","Action":"build-fail"}"##, "\n",
    r##"{"Time":"2026-11-21T14:21:56.44563-06:00","Action":"start","Package":"example.com/m/broken"}"##, "\n",
    r##"{"Time":"2026-11-21T14:21:56.445893-06:00","Action":"output","Package":"example.com/m/broken","##,
    r##""Output":"FAIL\texample.com/m/broken [build failed]\n","OutputType":"frame"}"##, "\n",
    r##"{"Time":"2026-11-21T14:21:56.445951-06:00","Action":"fail","Package":"example.com/m/broken","Elapsed":0,"##,
    r##""FailedBuild":"example.com/m/broken [example.com/m/broken.test]"}"##, "\n",
);

/// `go test ./...` over the broken package and others that ran, one of them panicking; stack trimmed.
pub(crate) const ALL_PLAIN: &str = concat!(
    "# example.com/m/broken [example.com/m/broken.test]\n",
    "broken/b.go:3:23: cannot use \"x\" (untyped string constant) as int value in return statement\n",
    "FAIL\texample.com/m/broken [build failed]\n",
    "?   \texample.com/m/notests\t[no test files]\n",
    "ok  \texample.com/m/ok\t0.366s\n",
    "--- FAIL: TestP (0.00s)\n",
    "panic: assignment to entry in nil map [recovered, repanicked]\n",
    "\n",
    "goroutine 6 [running]:\n",
    "\t/tmp/gorec.pEbK/panics/p_test.go:3 +0x34\n",
    "FAIL\texample.com/m/panics\t0.200s\n",
    "ok  \texample.com/m/skipped\t0.211s\n",
    "--- FAIL: TestFail (0.00s)\n",
    "    t_test.go:6: want 2, got 3\n",
    "FAIL\n",
    "FAIL\texample.com/m/table\t0.182s\n",
    "FAIL\n",
);

/// `go test` outside a module, as go prints it: a setup failure with no package line.
const NO_MODULE: &str =
    "go: cannot find main module, but found .git/config in /x\n\tto create a module there, run:\n\tgo mod init\n";

#[test]
fn build_errors_gives_a_failed_builds_first_errors_and_none_for_failing_tests() {
    let compile = "broken/b.go:3:23: cannot use \"x\" (untyped string constant) as int value in return statement";
    let progress = "go: downloading example.com/dep v1.0.0\nok  \texample.com/m/ok\t0.065s\n";
    let rows: [(&str, &str, Option<Vec<&str>>); 10] = [
        ("broken-plain", BROKEN_PLAIN, Some(vec![compile])),
        ("broken-json", BROKEN_JSON, Some(vec![compile])),
        ("all-plain", ALL_PLAIN, Some(vec![compile])),
        ("no module", NO_MODULE, Some(vec!["go: cannot find main module, but found .git/config in /x"])),
        (
            "a tab-led position is not a position line",
            concat!(
                "t_test.go:4:2: missing dependency\n\tcopy.go:9:9: git fetch note\n",
                "FAIL\texample.com/m [setup failed]\n",
            ),
            Some(vec!["t_test.go:4:2: missing dependency"]),
        ),
        (
            "nearest position",
            "a.go:1:2: first\nb.go:3:4: second\nFAIL\texample.com/m [build failed]\n",
            Some(vec!["b.go:3:4: second"]),
        ),
        (
            "position before another package",
            concat!(
                "a.go:1:2: earlier\nok  \texample.com/other\t0.1s\n\tfatal: error\nplain line\n",
                "FAIL\texample.com/m [setup failed]\n",
            ),
            Some(vec!["FAIL\texample.com/m [setup failed]"]),
        ),
        ("progress only", progress, None),
        ("table-plain", TABLE_PLAIN, None),
        ("table-json", TABLE_JSON, None),
    ];
    for (name, output, expected) in rows {
        let expected = expected.map(|errors| errors.into_iter().map(str::to_string).collect::<Vec<_>>());
        assert_eq!(build_errors(&RunLog::text(output)), expected, "{name}");
    }
}
