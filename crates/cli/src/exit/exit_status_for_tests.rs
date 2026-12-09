use super::{exit_status_for, ExitStatus};
use crate::report::{CheckReport, Problem, Report, Verdict};
use receipts::Verdict as R;

fn check(id: &str, verdict: Verdict) -> CheckReport {
    CheckReport { id: id.to_string(), kind: "test".to_string(), verdict, ..Default::default() }
}

fn report(verdicts: &[Verdict]) -> Report {
    Report {
        verb: "run",
        checks: verdicts.iter().enumerate().map(|(i, v)| check(&format!("c{i}"), *v)).collect(),
        ..Default::default()
    }
}

#[test]
fn a_failure_beats_a_break() {
    assert_eq!(exit_status_for(&report(&[Verdict::Receipt(R::Broken), Verdict::Receipt(R::Failed)])) as u8, 1);
}

#[test]
fn a_break_beats_a_missing_tool() {
    assert_eq!(exit_status_for(&report(&[Verdict::Receipt(R::NotAvailable), Verdict::Receipt(R::Broken)])) as u8, 5);
}

#[test]
fn a_hang_is_a_break() {
    assert_eq!(exit_status_for(&report(&[Verdict::Receipt(R::Proven), Verdict::Receipt(R::Hung)])), ExitStatus::Broke);
}

#[test]
fn a_missing_tool_beats_no_tests() {
    assert_eq!(exit_status_for(&report(&[Verdict::Receipt(R::NoTests), Verdict::Receipt(R::NotAvailable)])) as u8, 3);
}

#[test]
fn no_tests_beats_unproven() {
    assert_eq!(exit_status_for(&report(&[Verdict::Unproven, Verdict::Receipt(R::NoTests)])) as u8, 4);
}

#[test]
fn unproven_is_six() {
    assert_eq!(exit_status_for(&report(&[Verdict::Receipt(R::Proven), Verdict::Unproven])) as u8, 6);
}

#[test]
fn a_partial_run_that_passed_is_six() {
    let r = Report { partial: true, ..report(&[Verdict::Receipt(R::Proven), Verdict::Receipt(R::Proven)]) };
    assert_eq!(exit_status_for(&r) as u8, 6);
}

#[test]
fn a_partial_run_with_a_failure_is_one() {
    let r = Report { partial: true, ..report(&[Verdict::Receipt(R::Proven), Verdict::Receipt(R::Failed)]) };
    assert_eq!(exit_status_for(&r) as u8, 1);
}

#[test]
fn problems_beat_everything() {
    let r = Report {
        problems: vec![Problem { file: "jin.toml".to_string(), line: 3, col: 1, ..Default::default() }],
        ..report(&[Verdict::Receipt(R::Failed), Verdict::Receipt(R::Broken), Verdict::Receipt(R::NotAvailable), Verdict::Receipt(R::NoTests), Verdict::Unproven])
    };
    assert_eq!(exit_status_for(&r) as u8, 2);
}

#[test]
fn no_checks_is_a_usage_error() {
    assert_eq!(exit_status_for(&report(&[])) as u8, 2);
}

#[test]
fn every_check_proven_is_zero() {
    assert_eq!(exit_status_for(&report(&[Verdict::Receipt(R::Proven), Verdict::Receipt(R::Proven)])) as u8, 0);
}

fn checks_report(verdicts: &[Verdict]) -> Report {
    Report { verb: "checks", ..report(verdicts) }
}

#[test]
fn checks_with_sound_unproven_checks_is_zero() {
    assert_eq!(exit_status_for(&checks_report(&[Verdict::Unproven, Verdict::Unproven])) as u8, 0);
}

#[test]
fn checks_with_a_missing_program_is_three() {
    assert_eq!(exit_status_for(&checks_report(&[Verdict::Unproven, Verdict::Receipt(R::NotAvailable)])) as u8, 3);
}

#[test]
fn checks_with_a_problem_is_two() {
    let r = Report {
        problems: vec![Problem { file: "jin.toml".to_string(), line: 4, col: 9, ..Default::default() }],
        ..checks_report(&[Verdict::Receipt(R::NotAvailable), Verdict::Unproven])
    };
    assert_eq!(exit_status_for(&r) as u8, 2);
}

#[test]
fn checks_with_no_check_is_two() {
    assert_eq!(exit_status_for(&checks_report(&[])) as u8, 2);
}

#[test]
fn checks_keeps_the_order_for_a_failure() {
    assert_eq!(exit_status_for(&checks_report(&[Verdict::Unproven, Verdict::Receipt(R::Failed)])) as u8, 1);
}

#[test]
fn a_run_with_an_unproven_check_is_still_six() {
    assert_eq!(exit_status_for(&report(&[Verdict::Unproven])) as u8, 6);
}

#[test]
fn a_disputed_check_is_five_after_a_failure_and_before_the_rest() {
    let rows = [
        ("disputed alone", vec![Verdict::Disputed], 5),
        ("disputed beside proven", vec![Verdict::Receipt(R::Proven), Verdict::Disputed], 5),
        ("a failure beats it", vec![Verdict::Disputed, Verdict::Receipt(R::Failed)], 1),
        ("it beats a missing tool", vec![Verdict::Receipt(R::NotAvailable), Verdict::Disputed], 5),
        ("it beats no tests", vec![Verdict::Receipt(R::NoTests), Verdict::Disputed], 5),
        ("it beats unproven", vec![Verdict::Unproven, Verdict::Disputed], 5),
    ];
    let mut failures = Vec::new();
    for (name, verdicts, expected) in rows {
        let got = exit_status_for(&report(&verdicts)) as u8;
        if got != expected {
            failures.push(format!("{name}: got {got}, expected {expected}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_flaky_check_is_seven_where_flaky_does_not_count_and_proven_where_it_does() {
    let flaky = |counts: bool| CheckReport { flaky_counts: counts, ..check("f", Verdict::Receipt(R::Flaky)) };
    let proven = || check("p", Verdict::Receipt(R::Proven));
    let of = |verdict: Verdict| check("o", verdict);
    let rows = [
        ("flaky alone, not counting", vec![flaky(false)], 7),
        ("flaky beside proven, not counting", vec![proven(), flaky(false)], 7),
        ("flaky counting", vec![flaky(true)], 0),
        ("flaky counting beside proven", vec![proven(), flaky(true)], 0),
        ("flaky counting beside unproven", vec![flaky(true), of(Verdict::Unproven)], 6),
        ("it beats unproven", vec![of(Verdict::Unproven), flaky(false)], 7),
        ("no tests beats it", vec![flaky(false), of(Verdict::Receipt(R::NoTests))], 4),
        ("a missing tool beats it", vec![flaky(false), of(Verdict::Receipt(R::NotAvailable))], 3),
        ("a break beats it", vec![flaky(false), of(Verdict::Receipt(R::Broken))], 5),
        ("a failure beats it", vec![flaky(false), of(Verdict::Receipt(R::Failed))], 1),
    ];
    let mut failures = Vec::new();
    for (name, checks, expected) in rows {
        let got = exit_status_for(&Report { verb: "run", checks, ..Default::default() }) as u8;
        if got != expected {
            failures.push(format!("{name}: got {got}, expected {expected}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
