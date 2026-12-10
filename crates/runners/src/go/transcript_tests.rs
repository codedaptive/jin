use super::json_entries_tests::TABLE_JSON;
use super::plain_entries_tests::TABLE_PLAIN;
use super::transcript::transcript;
use crate::text::RunLog;

/// What go prints for `TABLE_JSON`'s run under `-v`, as test2json passes it on: `TABLE_V`'s lines, with each
/// subtest's `--- ` line unindented where the subtest ended and only the first closing `FAIL`.
const TABLE_JSON_TEXT: &str = concat!(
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
    "--- PASS: TestTable/case_1 (0.00s)\n",
    "=== RUN   TestTable/case_2\n",
    "    t_test.go:12: bad row\n",
    "--- FAIL: TestTable/case_2 (0.00s)\n",
    "--- FAIL: TestTable (0.00s)\n",
    "FAIL\n",
    "FAIL\texample.com/m/table\t0.069s\n",
);

/// A build's compiler lines on stderr among `-json` events, as `go test -json 2>&1` can interleave them.
const MIXED: &str = concat!(
    "# example.com/m/broken [example.com/m/broken.test]\n",
    "broken/b.go:3:23: cannot use \"x\" (untyped string constant) as int value in return statement\n",
    r#"{"Time":"2026-11-21T14:21:56.44563-06:00","Action":"start","Package":"example.com/m/broken"}"#,
    "\n",
    r#"{"Time":"2026-11-21T14:21:56.445893-06:00","Action":"output","Package":"example.com/m/broken","#,
    r#""Output":"FAIL\texample.com/m/broken [build failed]\n","OutputType":"frame"}"#,
    "\n",
    "FAIL",
);

#[test]
fn transcript_gives_the_text_go_prints_without_json() {
    let rows = [
        (TABLE_JSON, TABLE_JSON_TEXT),
        (
            MIXED,
            concat!(
                "# example.com/m/broken [example.com/m/broken.test]\n",
                "broken/b.go:3:23: cannot use \"x\" (untyped string constant) as int value in return statement\n",
                "FAIL\texample.com/m/broken [build failed]\n",
                "FAIL",
            ),
        ),
        (TABLE_PLAIN, TABLE_PLAIN),
        ("\x1b[31m--- FAIL: TestFail (0.00s)\x1b[0m\n", "--- FAIL: TestFail (0.00s)\n"),
        // One event's output holding two lines, then a line printed in two events, its colour split between them.
        (
            concat!(
                r#"{"Action":"output","Output":"    a_test.go:1: one\n    a_test.go:2: two\n"}"#,
                "\n",
                r#"{"Action":"output","Output":"--- FAIL: TestA \u001b[3"}"#,
                "\n",
                r#"{"Action":"output","Output":"1m(0.00s)\n"}"#,
                "\n",
                "trailing",
            ),
            "    a_test.go:1: one\n    a_test.go:2: two\n--- FAIL: TestA (0.00s)\ntrailing",
        ),
        // An os command across a newline, ended in the next event: the lines around it join.
        (
            concat!(
                r#"{"Action":"output","Output":"a\u001b]0;t\nb"}"#,
                "\n",
                r#"{"Action":"output","Output":"\u0007c\n"}"#,
                "\n",
                "d",
            ),
            "ac\nd",
        ),
        // An os command never ended swallows the events and lines after it.
        (concat!(r#"{"Action":"output","Output":"a\u001b]x\n"}"#, "\n", "b\nc\n"), "a"),
        // An os command ended by ESC backslash on a plain line, after a crlf inside it.
        (concat!(r#"{"Action":"output","Output":"a\u001b]8;;x\r\n"}"#, "\n", "y\x1b\\b\r\nc"), "ab\nc"),
        // Colour on both sides of an event's crlf.
        (r#"{"Action":"output","Output":"a\u001b[1m\r\u001b[0m\n"}"#, "a"),
    ];
    for (output, expected) in rows {
        let lines: Vec<String> = transcript(&RunLog::text(output)).collect();
        assert_eq!(lines, expected.lines().collect::<Vec<_>>(), "output: {output}");
    }
}
