// codechi:test zut
use super::Cargo;
use cjin_runner::{Ending, MetFault, RunError, StopKind, TestRun};
use std::time::Instant;

macro_rules! keep_finished_rows {
    ($($name:ident => $label:literal),* $(,)?) => {$ (
        #[test]
        fn $name() { keep_finished_row($label); }
    )*};
}

keep_finished_rows! {
    keep_finished_keeps_only_finished_results_of_a_faulted_run => "one",
    keep_finished_one_finished => "one finished",
    keep_finished_one_unfaulted => "one unfaulted",
    keep_finished_finished_failure => "finished failure",
    keep_finished_nothing_finished => "nothing finished",
    keep_finished_existing_wins => "existing wins",
    keep_finished_other_error => "other error",
    keep_finished_tool_fault_keeps_finished => "tool fault keeps finished",
}

fn keep_finished_row(selected: &str) {
    let met = Instant::now();
    let f1 = MetFault::new("cargo", "cargo test", "first", "internal", met);
    let f2 = MetFault::new("cargo", "cargo test", "wait failed", "internal", met);
    for (label, count, names, run_fault, output, existing, bounded, expected_fault, kept_kind) in [
        ("one", 1, &["a"][..], Some(f2.clone()), "", None, true, Some(f2.clone()), "one empty"),
        ("one finished", 1, &["a"][..], Some(f2.clone()), "test a ... FAILED\n", None, true, None, "one failure"),
        ("one unfaulted", 1, &["a"][..], None, "", None, true, None, "whole"),
        ("finished failure", 2, &["a", "b"][..], Some(f2.clone()), "test a ... FAILED\n", None, true, None, "failure"),
        ("nothing finished", 2, &["a", "b"][..], Some(f2.clone()), "", None, true, Some(f2.clone()), "empty"),
        ("existing wins", 2, &["a", "b"][..], Some(f2.clone()), "", Some(f1.clone()), true, Some(f1.clone()), "empty"),
        ("other error", 1, &["a", "b"][..], Some(f2.clone()), "", None, false, None, "other"),
        ("tool fault keeps finished", 2, &["a", "b"][..], Some(f2.clone()), "test a ... FAILED\n", None, false, None, "tool"),
    ] {
        if label != selected { continue; }
        let run = TestRun {
            leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
            fault: run_fault, why: "wait failed".into(), output: output.into(), duration_ms: 30,
            rows: vec![], group: None, untracked: vec![],
        };
        let error = if bounded {
            RunError::from(Ending::Bounded { message: "bound".into(), stop: StopKind::Bound }).with_fault(existing)
        } else if kept_kind == "tool" {
            RunError::from(cjin_runner::StepFault::Tool(f1.clone()))
        } else { RunError::from(Ending::Fatal("other".into())) };
        let result = Cargo::keep_finished(error, Some(run.clone()), count, names);
        if kept_kind == "other" {
            assert_eq!(result, RunError::from(Ending::Fatal("other".into()))
                .with_kept(vec![None, None]).with_fault(Some(f2.clone())));
            return;
        }
        if kept_kind == "tool" {
            assert_eq!(result, RunError::from(Ending::Fatal("cargo: cargo test: first".into()))
                .with_fault(Some(f1.clone())).with_kept(vec![Some(TestRun {
                    reason: Some(cjin_rows::Reason::Reported), fault: Some(f2.clone()), duration_ms: 15,
                    outcome: "fail".into(), output: "test a ... FAILED".into(), why: String::new(), ..run
                }), None]));
            return;
        }
        let RunError { ending: Ending::Bounded { message, stop }, kept, faults, .. } = result else { panic!("{label}: {result:?}") };
        assert_eq!(message, "bound");
        assert_eq!(stop, StopKind::Bound);
        assert_eq!(faults.into_iter().next(), expected_fault);
        let expected = match kept_kind {
            "whole" => vec![Some(run)],
            "one failure" => vec![Some(TestRun {
                reason: Some(cjin_rows::Reason::Reported), fault: Some(f2.clone()), duration_ms: 30,
                outcome: "fail".into(), output: "test a ... FAILED".into(), why: String::new(), ..run
            })],
            "failure" => vec![Some(TestRun {
                reason: Some(cjin_rows::Reason::Reported), fault: Some(f2.clone()), duration_ms: 15,
                outcome: "fail".into(), output: "test a ... FAILED".into(), why: String::new(), ..run
            }), None],
            "one empty" => vec![None],
            "empty" => vec![None, None],
            _ => panic!("unexpected row"),
        };
        assert_eq!(kept, expected);
    }
}
