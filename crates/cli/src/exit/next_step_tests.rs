use super::{next_step, ExitStatus};
use crate::report::{CheckReport, FailingTest, Problem, Report, Verdict};
use receipts::Verdict as R;

fn check(id: &str, verdict: Verdict) -> CheckReport {
    CheckReport { id: id.to_string(), kind: "test".to_string(), verdict, ..Default::default() }
}

fn failing(n: usize) -> Vec<FailingTest> {
    (0..n).map(|i| FailingTest { name: format!("t{i}"), ..Default::default() }).collect()
}

fn report(checks: Vec<CheckReport>) -> Report {
    Report { verb: "run", checks, ..Default::default() }
}

#[test]
fn two_failing_tests_are_counted_and_rerun_with_failed() {
    let r = report(vec![
        check("store-unit", Verdict::Receipt(R::Proven)),
        CheckReport { failures: failing(2), ..check("search-unit", Verdict::Receipt(R::Failed)) },
    ]);
    assert_eq!(
        next_step(&r, ExitStatus::Failed),
        "fix the 2 failing tests above, then run: ccjin run search-unit --failed"
    );
}

#[test]
fn one_failing_test_is_singular() {
    let r = report(vec![CheckReport { failures: failing(1), ..check("search-unit", Verdict::Receipt(R::Failed)) }]);
    assert_eq!(
        next_step(&r, ExitStatus::Failed),
        "fix the 1 failing test above, then run: ccjin run search-unit --failed"
    );
}

#[test]
fn failures_are_summed_over_every_failed_check() {
    let r = report(vec![
        CheckReport { failures: failing(1), ..check("a", Verdict::Receipt(R::Failed)) },
        CheckReport { failures: failing(2), ..check("b", Verdict::Receipt(R::Failed)) },
    ]);
    assert_eq!(next_step(&r, ExitStatus::Failed), "fix the 3 failing tests above, then run: ccjin run a b --failed");
}

#[test]
fn a_failure_with_no_named_test_reruns_without_failed() {
    let r = report(vec![check("lint", Verdict::Receipt(R::Failed)), check("unit", Verdict::Receipt(R::Proven))]);
    assert_eq!(next_step(&r, ExitStatus::Failed), "fix the failure above, then run: ccjin run lint");
}

#[test]
fn missing_tools_are_named_once_each() {
    let r = report(vec![
        CheckReport { missing_tool: Some("docker".to_string()), ..check("a", Verdict::Receipt(R::NotAvailable)) },
        CheckReport { missing_tool: Some("node".to_string()), ..check("b", Verdict::Receipt(R::NotAvailable)) },
        CheckReport { missing_tool: Some("docker".to_string()), ..check("c", Verdict::Receipt(R::NotAvailable)) },
    ]);
    assert_eq!(next_step(&r, ExitStatus::NotAvailable), "install docker, node");
}

#[test]
fn no_named_tool_points_at_ccjin_checks() {
    let r = report(vec![check("a", Verdict::Receipt(R::NotAvailable))]);
    assert_eq!(next_step(&r, ExitStatus::NotAvailable), "install what the check needs: see ccjin checks");
}

#[test]
fn no_tests_points_at_the_command() {
    let r = report(vec![check("a", Verdict::Receipt(R::NoTests))]);
    assert_eq!(next_step(&r, ExitStatus::NoTests), "this check ran no test: see its command");
}

#[test]
fn a_break_names_the_first_reason() {
    let r = report(vec![
        check("a", Verdict::Receipt(R::Proven)),
        CheckReport { reason: Some("no disk space".to_string()), ..check("b", Verdict::Receipt(R::Broken)) },
        CheckReport { reason: Some("no output for 300 s".to_string()), ..check("c", Verdict::Receipt(R::Hung)) },
    ]);
    assert_eq!(next_step(&r, ExitStatus::Broke), "the run broke: no disk space; run again");
}

#[test]
fn a_break_with_no_reason() {
    let r = report(vec![check("a", Verdict::Receipt(R::Hung))]);
    assert_eq!(next_step(&r, ExitStatus::Broke), "the run broke; run again");
}

#[test]
fn a_partial_pass_asks_for_the_whole_check() {
    let r = Report { partial: true, ..report(vec![check("search-unit", Verdict::Receipt(R::Proven)), check("b", Verdict::Receipt(R::Proven))]) };
    assert_eq!(next_step(&r, ExitStatus::Unproven), "those tests pass; now the whole check: ccjin run search-unit b");
}

#[test]
fn unproven_asks_for_a_run() {
    let r = Report { verb: "status", ..report(vec![check("a", Verdict::Unproven)]) };
    assert_eq!(next_step(&r, ExitStatus::Unproven), "ccjin run");
}

#[test]
fn an_owed_check_is_run_on_each_owed_platform() {
    let owed = |id: &str, platforms: &[&str]| CheckReport {
        owed: platforms.iter().map(|p| p.to_string()).collect(),
        ..check(id, Verdict::Unproven)
    };
    let rows = [
        (
            "one owed check, one platform",
            vec![owed("demo", &["P2"])],
            "each platform the check names needs its own receipt: on P2, run: ccjin run demo",
        ),
        (
            "one owed check, two platforms",
            vec![owed("demo", &["P2", "P3"])],
            "each platform the check names needs its own receipt: on P2 and P3, run: ccjin run demo",
        ),
        (
            "two owed checks, three platforms on the second",
            vec![owed("demo", &["P2"]), check("p", Verdict::Receipt(R::Proven)), owed("unit", &["P1", "P2", "P3"])],
            "each platform the check names needs its own receipt: on P2, run: ccjin run demo; on P1, P2 and P3, run: ccjin run \
             unit",
        ),
        (
            "owed beside plain unproven checks",
            vec![check("a", Verdict::Unproven), owed("demo", &["P2", "P3"]), check("b", Verdict::Unproven)],
            "ccjin run a b; each platform the check names needs its own receipt: on P2 and P3, run: ccjin run demo",
        ),
        (
            "ids that need quoting",
            vec![check("a b", Verdict::Unproven), owed("it's", &["P2"])],
            "ccjin run 'a b'; each platform the check names needs its own receipt: on P2, run: ccjin run 'it'\\''s'",
        ),
    ];
    let mut failures = Vec::new();
    for (name, checks, expected) in rows {
        let got = next_step(&report(checks), ExitStatus::Unproven);
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_problem_gives_its_fix() {
    let r = Report {
        problems: vec![
            Problem { fix: "add a command".to_string(), ..Default::default() },
            Problem { fix: "name a kind".to_string(), ..Default::default() },
        ],
        ..report(vec![])
    };
    assert_eq!(next_step(&r, ExitStatus::Usage), "add a command");
}

#[test]
fn no_check_matched() {
    let rows = [
        ("one asked", vec!["typo".into()], "no check matches \"typo\": see ccjin checks"),
    ];
    for (name, asked, expected) in rows {
        let r = Report { asked, ..report(vec![]) };
        assert_eq!(next_step(&r, ExitStatus::Usage), expected, "{name}");
    }
}

#[test]
fn a_written_receipt_is_to_be_saved() {
    let r = report(vec![
        check("a", Verdict::Receipt(R::Proven)),
        CheckReport {
            receipt_file: Some("validation/jin/b/8b21d04c7e11a3f2.json".to_string()),
            ..check("b", Verdict::Receipt(R::Proven))
        },
    ]);
    assert_eq!(next_step(&r, ExitStatus::Proven), "save the receipt files under validation/jin/ with your work");
}

#[test]
fn all_proven_from_receipts_has_nothing_to_do() {
    let r = report(vec![check("a", Verdict::Receipt(R::Proven))]);
    assert_eq!(next_step(&r, ExitStatus::Proven), "nothing to do: every selected check is proven");
}

#[test]
fn clean_check_files_point_at_a_run() {
    let r = Report { verb: "checks", ..report(vec![check("a", Verdict::Unproven), check("b", Verdict::Unproven)]) };
    assert_eq!(next_step(&r, ExitStatus::Proven), "every check file reads clean; to prove the checks: ccjin run");
}

#[test]
fn checks_with_a_missing_program_asks_to_install_it() {
    let r = Report {
        verb: "checks",
        ..report(vec![
            check("a", Verdict::Unproven),
            CheckReport { missing_tool: Some("docker".to_string()), ..check("b", Verdict::Receipt(R::NotAvailable)) },
        ])
    };
    assert_eq!(next_step(&r, ExitStatus::NotAvailable), "install docker");
}

#[test]
fn checks_with_no_declared_check_asks_for_one() {
    let r = Report { verb: "checks", ..report(vec![]) };
    assert_eq!(next_step(&r, ExitStatus::Usage), "add a [[check]] table to a tracked jin.toml");
}

#[test]
fn status_with_no_check_matched_still_points_at_ccjin_checks() {
    let r = Report { verb: "status", asked: vec!["typo".into()], ..report(vec![]) };
    assert_eq!(next_step(&r, ExitStatus::Usage), "no check matches \"typo\": see ccjin checks");
}

#[test]
fn a_disputed_check_is_settled_with_a_fresh_run_before_any_break() {
    let broken = CheckReport { reason: Some("no disk space".to_string()), ..check("b", Verdict::Receipt(R::Broken)) };
    let rows = [
        ("one disputed", vec![check("demo", Verdict::Disputed)], "the receipts disagree: settle it with a new whole run: ccjin run demo --fresh"),
        ("disputed after a break", vec![broken.clone(), check("x", Verdict::Disputed), check("p", Verdict::Receipt(R::Proven)), check("y", Verdict::Disputed)], "the receipts disagree: settle it with a new whole run: ccjin run x y --fresh"),
        ("no dispute", vec![check("p", Verdict::Receipt(R::Proven)), broken], "the run broke: no disk space; run again"),
    ];
    let mut failures = Vec::new();
    for (name, checks, expected) in rows {
        let got = next_step(&report(checks), ExitStatus::Broke);
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_flaky_check_names_the_checks_flaky_does_not_count_for() {
    let flaky = |id: &str, counts: bool| CheckReport { flaky_counts: counts, ..check(id, Verdict::Receipt(R::Flaky)) };
    let rows = [
        (vec![flaky("demo", false)], "a test passed only when run again: see ccjin show demo; fix it, or count it with --flaky-ok"),
        (
            vec![check("unit", Verdict::Receipt(R::Proven)), flaky("ok", true), flaky("a", false), flaky("b", false)],
            "a test passed only when run again: see ccjin show a b; fix it, or count it with --flaky-ok",
        ),
    ];
    for (checks, expected) in rows {
        assert_eq!(next_step(&report(checks), ExitStatus::Flaky), expected);
    }
}

#[test]
fn files_that_are_not_receipts_are_removed_or_restored_before_the_run() {
    let bad = |id: &str, files: &[&str]| CheckReport {
        not_receipts: files.iter().map(|f| f.to_string()).collect(),
        ..check(id, Verdict::Unproven)
    };
    let rows = [
        (
            "one file",
            vec![bad("demo", &["validation/jin/demo/x.json"]), check("other", Verdict::Receipt(R::Proven))],
            "remove validation/jin/demo/x.json, or restore it from history; then: ccjin run",
        ),
        (
            "files of two checks, in report order",
            vec![
                bad("b", &["validation/jin/b/1.json", "validation/jin/b/2.json"]),
                bad("a", &["validation/jin/a/3.json"]),
            ],
            "remove validation/jin/b/1.json, validation/jin/b/2.json, validation/jin/a/3.json, or restore them from \
             history; then: ccjin run",
        ),
        (
            "beside an owed check",
            vec![
                bad("demo", &["validation/jin/demo/x.json"]),
                CheckReport { owed: vec!["P2".into()], ..check("unit", Verdict::Unproven) },
            ],
            "remove validation/jin/demo/x.json, or restore it from history; then: ccjin run demo; each platform the \
             check names needs its own receipt: on P2, run: ccjin run unit",
        ),
    ];
    let mut failures = Vec::new();
    for (name, checks, expected) in rows {
        let got = next_step(&Report { verb: "status", ..report(checks) }, ExitStatus::Unproven);
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn an_ad_hoc_check_is_run_again_by_its_words() {
    let adhoc = |verdict: Verdict| CheckReport {
        local: true,
        adhoc: vec!["sh".to_string(), "-c".to_string(), "echo hi".to_string()],
        receipt: Some("0123456789abcdef".to_string()),
        ..check("sh -c echo hi", verdict)
    };
    let owed = CheckReport { owed: vec!["P2".to_string()], ..adhoc(Verdict::Unproven) };
    let partial = Report { partial: true, ..report(vec![adhoc(Verdict::Receipt(R::Proven))]) };
    let rows = [
        (
            "failed with named tests",
            report(vec![CheckReport { failures: failing(2), ..adhoc(Verdict::Receipt(R::Failed)) }]),
            ExitStatus::Failed,
            "fix the 2 failing tests above, then run: ccjin run --failed -- sh -c 'echo hi'",
        ),
        (
            "failed with no named test",
            report(vec![adhoc(Verdict::Receipt(R::Failed))]),
            ExitStatus::Failed,
            "fix the failure above, then run: ccjin run -- sh -c 'echo hi'",
        ),
        (
            "partial",
            partial,
            ExitStatus::Unproven,
            "those tests pass; now the whole check: ccjin run -- sh -c 'echo hi'",
        ),
        (
            "flaky",
            report(vec![adhoc(Verdict::Receipt(R::Flaky))]),
            ExitStatus::Flaky,
            "a test passed only when run again: see ccjin show 0123456789abcdef; fix it, or count it with --flaky-ok",
        ),
        (
            "disputed",
            report(vec![adhoc(Verdict::Disputed)]),
            ExitStatus::Broke,
            "the receipts disagree: settle it with a new whole run: ccjin run --fresh -- sh -c 'echo hi'",
        ),
        (
            "owed",
            report(vec![owed]),
            ExitStatus::Unproven,
            "each platform the check names needs its own receipt: on P2, run: ccjin run -- sh -c 'echo hi'",
        ),
        (
            "unproven here beside an owed check",
            report(vec![
                adhoc(Verdict::Unproven),
                CheckReport { owed: vec!["P2".to_string()], ..check("d", Verdict::Unproven) },
            ]),
            ExitStatus::Unproven,
            "ccjin run -- sh -c 'echo hi'; each platform the check names needs its own receipt: on P2, run: ccjin run \
             d",
        ),
    ];
    let mut failures = Vec::new();
    for (name, r, status, expected) in rows {
        let got = next_step(&r, status);
        if got != expected {
            failures.push(format!("{name}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
