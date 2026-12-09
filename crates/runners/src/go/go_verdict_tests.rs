use receipts::{Outcome, Verdict};

use super::build_errors_tests::{ALL_PLAIN, BROKEN_JSON, BROKEN_PLAIN};
use super::go_verdict::go_verdict;
use super::json_entries_tests::TABLE_JSON;
use super::read_tests::read_tests;
use super::ran_no_tests_tests::{NORUN_PLAIN, OK_JSON, SKIPPED_JSON};
use crate::text::RunLog;

/// (name, output, exit code, broken_when, verdict, reason).
type Row<'a> = (&'a str, &'a str, Option<i32>, &'a [String], Verdict, &'a str);

#[test]
fn go_verdict_takes_the_first_rule_that_applies() {
    let go_sum = "t_test.go:4:2: missing go.sum entry for module providing package example.com/dep; to add:";
    let missing_sum = format!("{go_sum}\n\tgo mod download example.com/dep\nFAIL\texample.com/m [setup failed]\n");
    let refused = "fixture: database refused the connection";
    let fixture = format!("{refused}\nok  \texample.com/m/ok\t0.065s\n");
    let broken_when = vec!["refused the connection".to_string()];
    let build = "the build failed: broken/b.go:3:23: cannot use \"x\" (untyped string constant) as int value in return statement";
    let go_line = "go: example.com/m/x: malformed import path \"bad path\": invalid char ' '";
    let setup = format!("{go_line}\nFAIL\texample.com/m/x [setup failed]\n");
    let setup_reason = format!("the build failed: {go_line}");
    let proxy_off = "t_test.go:4:2: example.com/dep@v1.2.0: module lookup disabled by GOPROXY=off";
    let no_download = format!("{proxy_off}\nFAIL\texample.com/m [setup failed]\n");
    let rows: [Row<'_>; 13] = [
        ("table-json", TABLE_JSON, Some(1), &[], Verdict::Failed, ""),
        ("broken-plain", BROKEN_PLAIN, Some(1), &[], Verdict::Failed, build),
        ("broken-json", BROKEN_JSON, Some(1), &[], Verdict::Failed, build),
        ("all-plain: a failed build and a panicking test", ALL_PLAIN, Some(1), &[], Verdict::Failed, build),
        ("setup failed", &setup, Some(1), &[], Verdict::Failed, &setup_reason),
        ("skipped-json", SKIPPED_JSON, Some(0), &[], Verdict::NoTests, ""),
        ("norun-plain", NORUN_PLAIN, Some(0), &[], Verdict::NoTests, ""),
        ("all-pass json", OK_JSON, Some(0), &[], Verdict::Proven, ""),
        ("ok lines, exit 1", "ok  \texample.com/m/ok\t0.065s\n", Some(1), &[], Verdict::Failed, ""),
        ("go.sum missing", &missing_sum, Some(1), &[], Verdict::Broken, go_sum),
        ("module download forbidden", &no_download, Some(1), &[], Verdict::Broken, proxy_off),
        ("broken_when", &fixture, Some(0), &broken_when, Verdict::Broken, refused),
        ("signal", OK_JSON, None, &[], Verdict::Broken, "the run was killed by a signal"),
    ];
    for (name, output, exit_code, broken_when, verdict, reason) in rows {
        let expected = Outcome { verdict, reason: reason.to_string(), exit_code };
        let log = RunLog::text(output);
        assert_eq!(go_verdict(&log, &read_tests(&log), exit_code, broken_when), expected, "{name}");
    }
}
