use super::answer_from_report;
use crate::report::{CheckReport, Report, Verdict};
use receipts::Verdict as R;

fn one(verdict: Verdict) -> Report {
    Report {
        verb: "status",
        checks: vec![CheckReport { id: "unit".into(), kind: "test".into(), verdict, ..Default::default() }],
        ..Default::default()
    }
}

#[test]
fn proven_text_exits_0_and_ends_with_its_next_step() {
    let a = answer_from_report(&one(Verdict::Receipt(R::Proven)), false);
    assert_eq!(a.code, 0);
    assert!(a.stdout.ends_with("\nnext: nothing to do: every selected check is proven\n"));
    assert_eq!(a.stderr, "");
    assert_eq!(a.savings, None);
    assert_eq!(a.line, None);
}

#[test]
fn unproven_json_is_one_object_with_exit_6_and_no_saved() {
    let a = answer_from_report(&one(Verdict::Unproven), true);
    assert_eq!(a.code, 6);
    assert!(a.stdout.starts_with("{\"verb\":\"status\""));
    assert!(a.stdout.ends_with(",\"exit\":6,\"next\":\"ccjin run\"}\n"));
    assert!(!a.stdout.contains("\"saved\""));
    assert_eq!(a.stdout.lines().count(), 1);
}

#[test]
fn no_checks_is_a_usage_exit_with_its_next_step() {
    let a = answer_from_report(&Report { verb: "run", ..Default::default() }, false);
    assert_eq!(a.code, 2);
    assert_eq!(a.stdout, "next: no check matches: see ccjin checks\n");
}

#[test]
fn a_failure_exits_1() {
    let a = answer_from_report(&one(Verdict::Receipt(R::Failed)), false);
    assert_eq!(a.code, 1);
    assert!(a.stdout.ends_with("next: fix the failure above, then run: ccjin run unit\n"));
}
