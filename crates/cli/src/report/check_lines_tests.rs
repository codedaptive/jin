use super::{check_lines, CheckReport, FailingTest, OtherReceipt, TestCounts, Verdict};
use receipts::{Number, Verdict as R};

const RECEIPT_LINE: &str = "  receipt: validation/jin/search-unit/8b21d04c7e11a3f2.json";

fn failed_run() -> CheckReport {
    CheckReport {
        id: "search-unit".to_string(),
        kind: "test".to_string(),
        verdict: Verdict::Receipt(R::Failed),
        tests: Some(TestCounts { passed: 86, failed: 2, skipped: 0 }),
        receipt_file: Some("validation/jin/search-unit/8b21d04c7e11a3f2.json".to_string()),
        ran_seconds: Some(41),
        failures: vec![
            FailingTest {
                name: "test_date_range_is_inclusive".to_string(),
                place: "search/tests/test_filters.py:57".to_string(),
                message: "assert 3 == 4".to_string(),
            },
            FailingTest {
                name: "test_empty_query_matches_all".to_string(),
                place: "search/tests/test_filters.py:91".to_string(),
                message: "IndexError: list index out of range".to_string(),
            },
        ],
        ..CheckReport::default()
    }
}

#[test]
fn a_failed_run_lists_each_failure_then_the_receipt_file() {
    assert_eq!(
        check_lines(&failed_run(), "run", 17),
        [
            "search-unit        test  failed  88 tests, 2 failed  ran 41 s",
            "  search/tests/test_filters.py:57  test_date_range_is_inclusive",
            "    assert 3 == 4",
            "  search/tests/test_filters.py:91  test_empty_query_matches_all",
            "    IndexError: list index out of range",
            "  receipt: validation/jin/search-unit/8b21d04c7e11a3f2.json",
        ]
    );
}

#[test]
fn log_tail_precedes_the_receipt_and_whole_output_follows_it() {
    let tail = vec![
        "src/store.rs:41:5: unused variable `id`".into(),
        "error: could not compile `store` due to 1 previous error".into(),
        "make: *** [lint] Error 101".into(),
    ];
    let rows = [
        (
            Some(tail),
            Some("validation/jin/lint/5c0e7a91d2b34f68.json".into()),
            Some("ccjin show 5c0e7a91d2b34f68 --log".into()),
            vec![
                "  last 3 lines of its output:",
                "    src/store.rs:41:5: unused variable `id`",
                "    error: could not compile `store` due to 1 previous error",
                "    make: *** [lint] Error 101",
                "  receipt: validation/jin/lint/5c0e7a91d2b34f68.json",
                "  whole output: ccjin show 5c0e7a91d2b34f68 --log",
            ],
        ),
        (None, None, Some("log not here".into()), vec!["  whole output: log not here"]),
        (None, None, None, vec![]),
        (Some(vec![]), None, None, vec![]),
    ];
    for (log_tail, receipt_file, whole_output, expected) in rows {
        let c = CheckReport {
            id: "lint".into(),
            kind: "command".into(),
            verdict: Verdict::Receipt(R::Failed),
            not_counted: true,
            log_tail,
            receipt_file,
            whole_output,
            ..CheckReport::default()
        };
        assert_eq!(check_lines(&c, "run", 4)[1..], expected, "{expected:?}");
    }
}

#[test]
fn gone_tests_follow_the_failures_and_precede_the_receipt_file() {
    let c = CheckReport { gone: vec!["t_beta".to_string(), "t_gamma".to_string()], ..failed_run() };
    assert_eq!(
        check_lines(&c, "run", 17),
        [
            "search-unit        test  failed  88 tests, 2 failed  ran 41 s",
            "  search/tests/test_filters.py:57  test_date_range_is_inclusive",
            "    assert 3 == 4",
            "  search/tests/test_filters.py:91  test_empty_query_matches_all",
            "    IndexError: list index out of range",
            "  gone since the last run: t_beta, t_gamma",
            "  receipt: validation/jin/search-unit/8b21d04c7e11a3f2.json",
        ]
    );
}

#[test]
fn flaky_tests_follow_the_failures_and_precede_the_gone_line() {
    let flaky = vec![
        FailingTest {
            name: "test_cache_expires".to_string(),
            place: "search/tests/test_cache.py:12".to_string(),
            message: "assert False".to_string(),
        },
        FailingTest {
            name: "test_ping".to_string(),
            place: "search/tests/test_net.py:3".to_string(),
            message: String::new(),
        },
    ];
    let c = CheckReport { flaky, gone: vec!["t_beta".to_string()], ..failed_run() };
    assert_eq!(
        check_lines(&c, "run", 17)[5..],
        [
            "  flaky  search/tests/test_cache.py:12  test_cache_expires",
            "    assert False",
            "  flaky  search/tests/test_net.py:3  test_ping",
            "  gone since the last run: t_beta",
            RECEIPT_LINE,
        ]
    );
}

#[test]
fn numbers_follow_the_gone_line_and_precede_the_receipt_file() {
    let n = |name: &str, value: f64, unit: &str| Number { name: name.to_string(), value, unit: unit.to_string() };
    let gone = vec!["t_beta".to_string()];
    let rows = [
        (vec![n("speed", 100.0, "ops")], "  numbers: speed=100 ops"),
        (vec![n("speed", 2.5, "ms"), n("hits", 0.0, "")], "  numbers: speed=2.5 ms, hits=0"),
        (vec![n("drift", -0.25, "%")], "  numbers: drift=-0.25 %"),
    ];
    for (numbers, line) in rows {
        let c = CheckReport { gone: gone.clone(), numbers, ..failed_run() };
        let lines = check_lines(&c, "run", 17);
        assert_eq!(lines[5..], ["  gone since the last run: t_beta", line, RECEIPT_LINE], "{line}");
    }
}

#[test]
fn other_platforms_follow_the_numbers_and_precede_the_receipt_file() {
    let other = |platform: &str, verdict, receipt: &str| OtherReceipt {
        platform: platform.to_string(),
        verdict,
        receipt: receipt.to_string(),
    };
    let others = vec![other("linux-x86_64", R::Proven, "5d0e7a1c9b3f2468"), other("windows-x86_64", R::Failed, "77aa")];
    let c = CheckReport { others, ..failed_run() };
    assert_eq!(
        check_lines(&c, "status", 17)[5..],
        [
            "  other    linux-x86_64  proven  receipt 5d0e7a1c9b3f2468",
            "  other    windows-x86_64  failed  receipt 77aa",
            RECEIPT_LINE,
        ]
    );
}

#[test]
fn a_local_run_marks_its_first_line_only() {
    let c = CheckReport { local: true, ..failed_run() };
    let lines = check_lines(&c, "run", 11);
    assert_eq!(lines[0], "search-unit  test  failed  88 tests, 2 failed  ran 41 s  (local)");
    assert_eq!(lines[5], "  receipt: validation/jin/search-unit/8b21d04c7e11a3f2.json");
}

#[test]
fn local_proof_follows_the_local_marker_when_present() {
    for (local, suffix) in [(false, "  local proof"), (true, "  (local)  local proof")] {
        let c = CheckReport { local, local_proof: true, ..failed_run() };
        assert!(check_lines(&c, "proven", 11)[0].ends_with(suffix), "{suffix}");
    }
}

#[test]
fn an_id_wider_than_the_width_is_not_cut() {
    let c = CheckReport { id: "abcdef".to_string(), kind: "test".to_string(), ..CheckReport::default() };
    assert_eq!(check_lines(&c, "status", 3), ["abcdef  test  unproven  no receipt for this code"]);
}

#[test]
fn a_sound_check_with_no_detail_ends_at_its_kind() {
    let c = CheckReport { id: "lint".to_string(), kind: "test".to_string(), ..CheckReport::default() };
    assert_eq!(check_lines(&c, "checks", 6), ["lint    test"]);
}

#[test]
fn a_sound_check_shows_its_reason_with_no_verdict_word() {
    let c = CheckReport {
        id: "search-unit".to_string(),
        kind: "test".to_string(),
        verdict: Verdict::Unproven,
        reason: Some("runner test; covers search/, Cargo.lock".to_string()),
        ..CheckReport::default()
    };
    assert_eq!(check_lines(&c, "checks", 12), ["search-unit   test  runner test; covers search/, Cargo.lock"]);
}

#[test]
fn a_check_whose_program_is_missing_says_not_available() {
    let c = CheckReport {
        id: "e2e".to_string(),
        kind: "test".to_string(),
        verdict: Verdict::Receipt(R::NotAvailable),
        reason: Some("docker is not installed".to_string()),
        missing_tool: Some("docker".to_string()),
        ..CheckReport::default()
    };
    assert_eq!(check_lines(&c, "checks", 4), ["e2e   test  not available  docker is not installed"]);
}

#[test]
fn an_unproven_status_line_keeps_its_verdict_word() {
    let c = CheckReport { id: "lint".to_string(), kind: "test".to_string(), ..CheckReport::default() };
    assert_eq!(check_lines(&c, "status", 4), ["lint  test  unproven  no receipt for this code"]);
}

#[test]
fn notes_come_last_one_line_each() {
    let notes = vec!["jin.toml:5:11  covers \"out/*.rs\" matches no checked-out file".to_string(), "b".to_string()];
    let c = CheckReport { notes, ..failed_run() };
    assert_eq!(
        check_lines(&c, "run", 17)[5..],
        [RECEIPT_LINE, "  note: jin.toml:5:11  covers \"out/*.rs\" matches no checked-out file", "  note: b"]
    );
}

#[test]
fn moved_results_follow_the_receipt_file_and_precede_the_notes() {
    let moved = Some(".jin/moved-results/1700000000000-2/results.xml".to_string());
    let c = CheckReport { moved_results: moved, notes: vec!["b".to_string()], ..failed_run() };
    assert_eq!(
        check_lines(&c, "run", 17)[5..],
        [RECEIPT_LINE, "  earlier results moved to: .jin/moved-results/1700000000000-2/results.xml", "  note: b"]
    );
}
