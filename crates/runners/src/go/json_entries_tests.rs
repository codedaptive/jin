use super::json_entries::json_entries;
use super::parse_event::parse_event;
use crate::{TestEntry, TestOutcome};

/// `go test -json ./table` recorded with go 1.27.3: a pass, a `t.Errorf` failure, a skip, and a table test whose
/// second row fails.
pub(crate) const TABLE_JSON: &str = concat!(
    r#"{"Time":"2026-11-21T14:21:46.163665-06:00","Action":"start","Package":"example.com/m/table"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.239335-06:00","Action":"run","Package":"example.com/m/table","Test":"TestPass"}"#,
    "\n",
    r#"{"Time":"2026-11-21T14:21:46.239702-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestPass","Output":"=== RUN   TestPass\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.240784-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestPass","Output":"--- PASS: TestPass (0.00s)\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.240836-06:00","Action":"pass","Package":"example.com/m/table","Test":"TestPass","#,
    r#""Elapsed":0}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.240895-06:00","Action":"run","Package":"example.com/m/table","Test":"TestFail"}"#,
    "\n",
    r#"{"Time":"2026-11-21T14:21:46.241028-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestFail","Output":"=== RUN   TestFail\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241072-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestFail","Output":"    t_test.go:6: want 2, got 3\n","OutputType":"error"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241185-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestFail","Output":"--- FAIL: TestFail (0.00s)\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241246-06:00","Action":"fail","Package":"example.com/m/table","Test":"TestFail","#,
    r#""Elapsed":0}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241273-06:00","Action":"run","Package":"example.com/m/table","Test":"TestSkip"}"#,
    "\n",
    r#"{"Time":"2026-11-21T14:21:46.241288-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestSkip","Output":"=== RUN   TestSkip\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241319-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestSkip","Output":"    t_test.go:7: not here\n"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241341-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestSkip","Output":"--- SKIP: TestSkip (0.00s)\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241349-06:00","Action":"skip","Package":"example.com/m/table","Test":"TestSkip","#,
    r#""Elapsed":0}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241363-06:00","Action":"run","Package":"example.com/m/table","Test":"TestTable"}"#,
    "\n",
    r#"{"Time":"2026-11-21T14:21:46.241371-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestTable","Output":"=== RUN   TestTable\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241379-06:00","Action":"run","Package":"example.com/m/table","#,
    r#""Test":"TestTable/case_1"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241399-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestTable/case_1","Output":"=== RUN   TestTable/case_1\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241418-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestTable/case_1","Output":"--- PASS: TestTable/case_1 (0.00s)\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241433-06:00","Action":"pass","Package":"example.com/m/table","#,
    r#""Test":"TestTable/case_1","Elapsed":0}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241442-06:00","Action":"run","Package":"example.com/m/table","#,
    r#""Test":"TestTable/case_2"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241523-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestTable/case_2","Output":"=== RUN   TestTable/case_2\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241564-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestTable/case_2","Output":"    t_test.go:12: bad row\n","OutputType":"error"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241603-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestTable/case_2","Output":"--- FAIL: TestTable/case_2 (0.00s)\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.241613-06:00","Action":"fail","Package":"example.com/m/table","#,
    r#""Test":"TestTable/case_2","Elapsed":0}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.244633-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Test":"TestTable","Output":"--- FAIL: TestTable (0.00s)\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.244662-06:00","Action":"fail","Package":"example.com/m/table","Test":"TestTable","#,
    r#""Elapsed":0}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.244685-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Output":"FAIL\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.244769-06:00","Action":"output","Package":"example.com/m/table","#,
    r#""Output":"FAIL\texample.com/m/table\t0.069s\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:46.244783-06:00","Action":"fail","Package":"example.com/m/table","Elapsed":0.081}"#,
    "\n",
);

/// The panicking test of `go test -json ./...`, with another package's line between its events; stack trimmed.
const PANIC_JSON: &str = concat!(
    r#"{"Time":"2026-11-21T14:21:50.949752-06:00","Action":"run","Package":"example.com/m/panics","Test":"TestP"}"#,
    "\n",
    r#"{"Time":"2026-11-21T14:21:50.949768-06:00","Action":"output","Package":"example.com/m/panics","Test":"TestP","#,
    r#""Output":"=== RUN   TestP\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.949782-06:00","Action":"output","Package":"example.com/m/panics","Test":"TestP","#,
    r#""Output":"--- FAIL: TestP (0.00s)\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.950934-06:00","Action":"output","Package":"example.com/m/ok","#,
    r#""Output":"ok  \texample.com/m/ok\t0.065s\n"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.955207-06:00","Action":"output","Package":"example.com/m/panics","Test":"TestP","#,
    r#""Output":"panic: assignment to entry in nil map [recovered, repanicked]\n"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.962382-06:00","Action":"output","Package":"example.com/m/panics","Test":"TestP","#,
    r#""Output":"\n"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.962418-06:00","Action":"output","Package":"example.com/m/panics","Test":"TestP","#,
    r#""Output":"goroutine 18 [running]:\n"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.962857-06:00","Action":"output","Package":"example.com/m/panics","Test":"TestP","#,
    r#""Output":"\t/tmp/gorec.pEbK/panics/p_test.go:3 +0x34\n"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.962971-06:00","Action":"fail","Package":"example.com/m/panics","Test":"TestP","#,
    r#""Elapsed":0}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.96298-06:00","Action":"output","Package":"example.com/m/panics","#,
    r#""Output":"FAIL\texample.com/m/panics\t0.075s\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.962989-06:00","Action":"fail","Package":"example.com/m/panics","Elapsed":0.079}"#,
    "\n",
);

const SKIPPED_JSON: &str = concat!(
    r#"{"Time":"2026-11-21T14:21:55.218248-06:00","Action":"start","Package":"example.com/m/skipped"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:55.218984-06:00","Action":"run","Package":"example.com/m/skipped","Test":"TestS"}"#,
    "\n",
    r#"{"Time":"2026-11-21T14:21:55.219031-06:00","Action":"output","Package":"example.com/m/skipped","Test":"TestS","#,
    r#""Output":"=== RUN   TestS\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:55.220777-06:00","Action":"output","Package":"example.com/m/skipped","Test":"TestS","#,
    r#""Output":"    s_test.go:3: no\n"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:55.22083-06:00","Action":"output","Package":"example.com/m/skipped","Test":"TestS","#,
    r#""Output":"--- SKIP: TestS (0.00s)\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:55.220868-06:00","Action":"skip","Package":"example.com/m/skipped","Test":"TestS","#,
    r#""Elapsed":0}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:55.220894-06:00","Action":"output","Package":"example.com/m/skipped","#,
    r#""Output":"PASS\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:55.220914-06:00","Action":"output","Package":"example.com/m/skipped","#,
    r#""Output":"ok  \texample.com/m/skipped\t(cached)\n"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:55.220933-06:00","Action":"pass","Package":"example.com/m/skipped","Elapsed":0.003}"#,
    "\n",
);

const NORUN_JSON: &str = concat!(
    r#"{"Time":"2026-11-21T14:21:53.170246-06:00","Action":"start","Package":"example.com/m/ok"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:53.256127-06:00","Action":"output","Package":"example.com/m/ok","#,
    r#""Output":"testing: warning: no tests to run\n"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:53.25763-06:00","Action":"output","Package":"example.com/m/ok","Output":"PASS\n","#,
    r#""OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:53.258452-06:00","Action":"output","Package":"example.com/m/ok","#,
    r#""Output":"ok  \texample.com/m/ok\t0.072s [no tests to run]\n"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:53.261692-06:00","Action":"pass","Package":"example.com/m/ok","Elapsed":0.091}"#, "\n",
);

/// An entry as `TestEntry` holds it: `place` and `message` given only for a failure the output explains.
pub(crate) fn entry(name: &str, outcome: TestOutcome, place: Option<&str>, message: Option<&str>) -> TestEntry {
    TestEntry {
        name: name.to_string(),
        outcome,
        place: place.map(str::to_string),
        message: message.map(str::to_string),
        flaky: false,
    }
}

#[test]
fn json_entries_gives_each_ended_test_and_row_in_event_order() {
    use TestOutcome::{Failed, Passed, Skipped};
    let rows: [(&str, Vec<TestEntry>); 4] = [
        (
            TABLE_JSON,
            vec![
                entry("TestPass", Passed, None, None),
                entry("TestFail", Failed, Some("t_test.go:6"), Some("want 2, got 3")),
                entry("TestSkip", Skipped, None, None),
                entry("TestTable/case_1", Passed, None, None),
                entry("TestTable/case_2", Failed, Some("t_test.go:12"), Some("bad row")),
                entry("TestTable", Failed, None, None),
            ],
        ),
        (
            PANIC_JSON,
            vec![entry("TestP", Failed, None, Some("assignment to entry in nil map [recovered, repanicked]"))],
        ),
        (SKIPPED_JSON, vec![entry("TestS", Skipped, None, None)]),
        (NORUN_JSON, vec![]),
    ];
    for (output, expected) in rows {
        assert_eq!(json_entries(output.lines().filter_map(parse_event)), expected, "output: {output}");
    }
}
