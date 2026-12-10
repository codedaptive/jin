use super::build_errors_tests::BROKEN_JSON;
use super::json_entries_tests::TABLE_JSON;
use super::plain_entries_tests::{TABLE_PLAIN, TABLE_V};
use super::ran_no_tests::ran_no_tests;
use super::read_tests::read_tests;
use crate::text::RunLog;

/// `go test -json ./skipped` recorded with go 1.27.3: the package's one test skips.
pub(crate) const SKIPPED_JSON: &str = concat!(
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

/// `go test -run '^Nope$' ./ok`: the filter matches no test.
pub(crate) const NORUN_PLAIN: &str = "ok  \texample.com/m/ok\t0.068s [no tests to run]\n";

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

const NOTESTS_JSON: &str = concat!(
    r#"{"Time":"2026-11-21T14:21:55.675064-06:00","Action":"start","Package":"example.com/m/notests"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:55.675717-06:00","Action":"output","Package":"example.com/m/notests","#,
    r#""Output":"?   \texample.com/m/notests\t[no test files]\n"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:55.675746-06:00","Action":"skip","Package":"example.com/m/notests","Elapsed":0.001}"#,
    "\n",
);

/// The `ok` package's events in `go test -json ./...` (all-json): its one test passes.
pub(crate) const OK_JSON: &str = concat!(
    r#"{"Time":"2026-11-21T14:21:50.881547-06:00","Action":"start","Package":"example.com/m/ok"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.949619-06:00","Action":"run","Package":"example.com/m/ok","Test":"TestOK"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.949694-06:00","Action":"output","Package":"example.com/m/ok","Test":"TestOK","#,
    r#""Output":"=== RUN   TestOK\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.949713-06:00","Action":"output","Package":"example.com/m/ok","Test":"TestOK","#,
    r#""Output":"--- PASS: TestOK (0.00s)\n","OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.949724-06:00","Action":"pass","Package":"example.com/m/ok","Test":"TestOK","#,
    r#""Elapsed":0}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.949736-06:00","Action":"output","Package":"example.com/m/ok","Output":"PASS\n","#,
    r#""OutputType":"frame"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.950934-06:00","Action":"output","Package":"example.com/m/ok","#,
    r#""Output":"ok  \texample.com/m/ok\t0.065s\n"}"#, "\n",
    r#"{"Time":"2026-11-21T14:21:50.962754-06:00","Action":"pass","Package":"example.com/m/ok","Elapsed":0.081}"#, "\n",
);

#[test]
fn ran_no_tests_counts_tests_that_ran_not_packages_or_skips() {
    let skipped_v = "=== RUN   TestS\n    s_test.go:3: no\n--- SKIP: TestS (0.00s)\nPASS\n\
ok  \texample.com/m/skipped\t(cached)\n";
    let norun_v = "testing: warning: no tests to run\nPASS\nok  \texample.com/m/ok\t0.053s [no tests to run]\n";
    // all-json in small: a package that does not build, one with no test files, one of only skips, and the ok
    // package that ran a test; the empty ones do not outweigh it.
    let all_json = format!("{BROKEN_JSON}{NOTESTS_JSON}{SKIPPED_JSON}{OK_JSON}");
    let rows: [(&str, &str, bool); 13] = [
        ("table-json", TABLE_JSON, false),
        ("table-v", TABLE_V, false),
        ("table-plain", TABLE_PLAIN, false),
        ("skipped-json", SKIPPED_JSON, true),
        ("skipped-v", skipped_v, true),
        // The stated limit: without -v an `ok` line is the only sign, and a package of only skips prints one too.
        ("skipped-plain", "ok  \texample.com/m/skipped\t(cached)\n", false),
        ("norun-plain", NORUN_PLAIN, true),
        ("norun-v", norun_v, true),
        ("norun-json", NORUN_JSON, true),
        ("notests-plain", "?   \texample.com/m/notests\t[no test files]\n", true),
        ("notests-json", NOTESTS_JSON, true),
        ("all-json", &all_json, false),
        ("all-json without the ok package", &all_json.replace(OK_JSON, ""), true),
    ];
    for (name, output, expected) in rows {
        let log = RunLog::text(output);
        assert_eq!(ran_no_tests(&log, &read_tests(&log)), expected, "{name}");
    }
}
