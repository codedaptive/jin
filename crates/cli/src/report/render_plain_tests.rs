use super::{render_plain, CheckReport, FailingTest, Problem, Report, TestCounts, Verdict};
use receipts::Verdict as R;

fn failure(place: &str, name: &str, message: &str) -> FailingTest {
    FailingTest { name: name.to_string(), place: place.to_string(), message: message.to_string() }
}

fn s5_run() -> Report {
    Report {
        verb: "run",
        checks: vec![
            CheckReport {
                id: "store-unit".to_string(),
                kind: "test".to_string(),
                verdict: Verdict::Receipt(R::Proven),
                tests: Some(TestCounts { passed: 214, failed: 0, skipped: 0 }),
                receipt: Some("3fa9c2e1b07d55a0".to_string()),
                answered: true,
                platform: Some("macos-arm64".to_string()),
                ..CheckReport::default()
            },
            CheckReport {
                id: "search-unit".to_string(),
                kind: "test".to_string(),
                verdict: Verdict::Receipt(R::Failed),
                tests: Some(TestCounts { passed: 86, failed: 2, skipped: 0 }),
                receipt: Some("8b21d04c7e11a3f2".to_string()),
                receipt_file: Some("validation/jin/search-unit/8b21d04c7e11a3f2.json".to_string()),
                ran_seconds: Some(41),
                failures: vec![
                    failure("search/tests/test_filters.py:57", "test_date_range_is_inclusive", "assert 3 == 4"),
                    failure(
                        "search/tests/test_filters.py:91",
                        "test_empty_query_matches_all",
                        "IndexError: list index out of range",
                    ),
                ],
                ..CheckReport::default()
            },
            CheckReport {
                id: "notes-integration".to_string(),
                kind: "test".to_string(),
                verdict: Verdict::Receipt(R::NotAvailable),
                reason: Some("it names the tool docker, which is not installed".to_string()),
                missing_tool: Some("docker".to_string()),
                ..CheckReport::default()
            },
        ],
        ..Report::default()
    }
}

#[test]
fn reply_notes_follow_checks_before_the_summary() {
    let r = Report { notes: vec!["first".into(), "second".into()], ..s5_run() };
    assert!(render_plain(&r, "fix").ends_with(
        "not installed\nnote: first\nnote: second\n\n3 checks: 1 proven, 1 failed, 1 not available\nnext: fix\n"
    ));
}

#[test]
fn s5_run_example_line_by_line() {
    let text = render_plain(&s5_run(), "fix the 2 failing tests above, then run: ccjin run search-unit --failed");
    let expected = [
        "store-unit         test  proven  214 tests  receipt 3fa9c2e1b07d55a0, macos-arm64; nothing it covers has changed; not run again",
        "search-unit        test  failed  88 tests, 2 failed  ran 41 s",
        "  search/tests/test_filters.py:57  test_date_range_is_inclusive",
        "    assert 3 == 4",
        "  search/tests/test_filters.py:91  test_empty_query_matches_all",
        "    IndexError: list index out of range",
        "  receipt: validation/jin/search-unit/8b21d04c7e11a3f2.json",
        "notes-integration  test  not available  it names the tool docker, which is not installed",
        "",
        "3 checks: 1 proven, 1 failed, 1 not available",
        "next: fix the 2 failing tests above, then run: ccjin run search-unit --failed",
    ];
    assert_eq!(text.lines().collect::<Vec<_>>(), expected);
    assert!(text.ends_with("--failed\n"));
}

#[test]
fn s5_status_example_has_no_summary() {
    let r = Report {
        verb: "status",
        checks: vec![
            CheckReport {
                id: "store-unit".to_string(),
                kind: "test".to_string(),
                level: Some("unit".to_string()),
                verdict: Verdict::Receipt(R::Proven),
                receipt: Some("3fa9c2e1b07d55a0".to_string()),
                platform: Some("macos-arm64".to_string()),
                ..CheckReport::default()
            },
            CheckReport {
                id: "search-unit".to_string(),
                kind: "test".to_string(),
                verdict: Verdict::Unproven,
                receipt: Some("8b21d04c7e11a3f2".to_string()),
                changed: vec!["search/filters.py".to_string()],
                receipt_verdict: Some(Verdict::Receipt(R::Failed)),
                ..CheckReport::default()
            },
        ],
        ..Report::default()
    };
    assert_eq!(
        render_plain(&r, "ccjin run"),
        "store-unit   test  proven  on this code  receipt 3fa9c2e1b07d55a0  (unit; macos-arm64)\n\
         search-unit  test  unproven  search/filters.py changed since receipt 8b21d04c7e11a3f2 (failed)\n\
         next: ccjin run\n"
    );
}

#[test]
fn problems_come_first_and_a_run_with_no_checks_has_no_summary() {
    let r = Report {
        verb: "run",
        problems: vec![Problem {
            file: "jin.toml".to_string(),
            line: 4,
            col: 1,
            what: "unknown key cmd".to_string(),
            fix: "use command".to_string(),
        }],
        ..Report::default()
    };
    assert_eq!(
        render_plain(&r, "fix jin.toml, then run: ccjin checks"),
        "jin.toml:4:1  unknown key cmd  use command\nnext: fix jin.toml, then run: ccjin checks\n"
    );
}

#[test]
fn a_single_check_run_says_one_check() {
    let r = Report {
        verb: "run",
        checks: vec![CheckReport {
            id: "a".to_string(),
            kind: "test".to_string(),
            verdict: Verdict::Receipt(R::Proven),
            tests: Some(TestCounts { passed: 1, failed: 0, skipped: 0 }),
            ran_seconds: Some(2),
            ..CheckReport::default()
        }],
        ..Report::default()
    };
    assert_eq!(render_plain(&r, "ccjin status"), "a  test  proven  1 test  ran 2 s\n\n1 check: 1 proven\nnext: ccjin status\n");
}
