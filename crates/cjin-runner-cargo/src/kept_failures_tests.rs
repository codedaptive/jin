// codechi:test zut
use super::Cargo;
use cjin_runner::{Ending, MetFault, RunError, StopKind, TestRun};
use std::time::Instant;

macro_rules! after_learning_rows {
    ($($name:ident => $row:literal),* $(,)?) => {$ (
        #[test]
        fn $name() { after_learning_row($row); }
    )*};
}

after_learning_rows! {
    after_learning_faulted_keeps_finished => 0,
    after_learning_unfaulted_keeps_failures => 1,
    after_learning_bounded_keeps_fault_on_first_reported => 2,
    after_learning_fatal_keeps_finished_with_run_fault_on_first => 3,
    after_learning_unfaulted_bounded_keeps_failures => 4,
    after_learning_never_started_carries_wait_fault => 5,
    after_learning_never_started_existing_fault_wins => 6,
    after_learning_never_started_unfaulted_keeps_failures => 7,
    after_learning_tool_fault_keeps_reported_failures => 8,
    after_learning_fatal_merges_kept_it_holds => 9,
}

fn after_learning_row(row: u8) {
    let fault = MetFault::new("cargo", "cargo test", "wait failed", "internal", Instant::now());
    let other = MetFault::new("cargo", "cargo test", "other", "internal", fault.met);
    let run = TestRun {
        leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
        fault: None, why: "wait failed".into(), output: "test a ... ok\ntest b ... FAILED\n".into(),
        duration_ms: 30, rows: vec![], group: None, untracked: vec![],
    };
    let reported = |outcome: &str, output: &str, fault: Option<MetFault>| TestRun {
        leftovers: vec![], input_gap: 0, outcome: outcome.into(), reason: Some(cjin_rows::Reason::Reported),
        fault, why: String::new(), output: output.into(), duration_ms: 10,
        rows: vec![], group: None, untracked: vec![],
    };
    let failures = vec![None, Some(("fail".into(), "test b ... FAILED".into())), None];
    let pass = || reported("pass", "test a ... ok", None);
    let fail = |fault| reported("fail", "test b ... FAILED", fault);
    let bounded = || RunError::from(Ending::Bounded { message: "time".into(), stop: StopKind::Bound });
    let (input_fault, preparation, expected) = match row {
        0 => (Some(fault.clone()), Ok(()), RunError::from(Ending::Unfinished {
            message: "cargo: cargo test: wait failed: no result; the next call runs it".into(),
        }).with_kept(vec![Some(pass()), Some(fail(None)), None]).with_fault(Some(fault.clone()))),
        1 => (None, Ok(()), RunError::from(Ending::Partial).with_kept(vec![None, Some(fail(None)), None])),
        2 => (Some(fault.clone()), Err(bounded()), bounded().with_kept(vec![
            Some(reported("pass", "test a ... ok", Some(fault.clone()))), Some(fail(None)), None,
        ])),
        3 => (Some(fault.clone()), Err(RunError::from(Ending::Fatal("lost".into()))),
            RunError::from(Ending::Fatal("lost".into())).with_kept(vec![
                Some(reported("pass", "test a ... ok", Some(fault.clone()))), Some(fail(None)), None,
            ])),
        4 => (None, Err(bounded()), bounded().with_kept(vec![None, Some(fail(None)), None])),
        5 => (Some(fault.clone()), Err(RunError::from(Ending::NeverStarted {
            message: "never".into(), stop: StopKind::Bound,
        })), RunError::from(Ending::Bounded {
            message: "never".into(), stop: StopKind::Bound,
        }).with_kept(vec![Some(reported("pass", "test a ... ok", Some(fault.clone()))), Some(fail(None)), None])),
        6 => (Some(fault.clone()), Err(RunError::from(Ending::NeverStarted {
            message: "never".into(), stop: StopKind::Bound,
        }).with_fault(Some(other.clone()))), RunError::from(Ending::Bounded {
            message: "never".into(), stop: StopKind::Bound,
        }).with_kept(vec![Some(reported("pass", "test a ... ok", Some(fault.clone()))), Some(fail(None)), None])
            .with_fault(Some(other.clone()))),
        7 => (None, Err(RunError::from(Ending::NeverStarted {
            message: "never".into(), stop: StopKind::Bound,
        })), RunError::from(Ending::Bounded {
            message: "never".into(), stop: StopKind::Bound,
        }).with_kept(vec![None, Some(fail(None)), None])),
        8 => (None, Err(RunError::from(cjin_runner::StepFault::Tool(other.clone()))),
            RunError::from(Ending::Fatal("cargo: cargo test: other".into())).with_fault(Some(other.clone()))
                .with_kept(vec![None, Some(fail(None)), None])),
        9 => (Some(fault.clone()), Err(RunError::from(Ending::Fatal("lost".into()))
                .with_kept(vec![Some(reported("fail", "held", None)), None, None])),
            RunError::from(Ending::Fatal("lost".into())).with_kept(vec![
                Some(reported("fail", "held", None)), Some(fail(Some(fault.clone()))), None,
            ])),
        _ => unreachable!(),
    };
    assert_eq!(Cargo::after_learning(&run, input_fault, preparation, &["a", "b", "c"], failures), expected);
}

#[test]
fn learn_inputs_widens_and_does_not_learn_an_untold_program() {
    use cjin_cases::{RunnerConfig, TestCase};
    use cjin_rows::{Row, LIST, WT};
    use std::collections::BTreeSet;

    let tracked = BTreeSet::from(["folder/one".to_string(), "folder/two".to_string()]);
    crate::call_store::fixture::with_tracked_reads(Ok(None), &tracked, &[], |cargo| {
        let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
        let case = TestCase::parse("r:a/test/suite::one", &config).unwrap();
        let mut run = TestRun {
            leftovers: vec![], input_gap: 0, outcome: "fail".into(), reason: None,
            fault: None, why: String::new(), output: String::new(), duration_ms: 0,
            rows: vec![], group: None, untracked: vec![],
        };
        let new = BTreeSet::from(["the-program".to_string()]);
        assert_eq!(cargo.learn_inputs(&mut run, &[&case], "a", &new), Ok(new));
        let store = cargo.reads.unwrap();
        assert!(store.programs(&case.id).unwrap().is_empty());
        assert!(cargo.store.programs(store, &case.id).is_empty());
        assert_eq!(cargo.notes(), ["the-program (inputs not known): results cover every tracked file for r:a/test/suite::one"]);
        let (name, hash, members) = run.group.as_ref().unwrap();
        for row in [
            Row::new(WT, "folder/one", "fixed-hash"),
            Row::new(WT, "folder/two", "fixed-hash"),
            Row::new(LIST, ".", "fixed-hash"),
            Row::new(LIST, "folder", "fixed-hash"),
        ] {
            assert!(members.contains(&row), "{members:?}");
        }
        assert!(run.rows.iter().any(|row| row.kind == cjin_rows::GROUP && row.name == *name && row.hash == *hash));
    });
}

#[test]
fn keep_failures_widens_a_passing_run_with_an_untold_program() {
    use cjin_cases::{RunnerConfig, TestCase};
    use cjin_rows::{Row, WT};
    use std::collections::BTreeSet;
    use std::ops::ControlFlow;

    let tracked = BTreeSet::from(["folder/one".to_string(), "folder/two".to_string()]);
    crate::call_store::fixture::with_tracked_reads(Ok(None), &tracked, &[], |cargo| {
        let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
        let case = TestCase::parse("r:a/test/suite::one", &config).unwrap();
        let mut run = TestRun {
            leftovers: vec![], input_gap: 0, outcome: "pass".into(), reason: None, fault: None,
            why: String::new(), output: "test one ... ok\ntest result: ok. 1 passed; 0 failed".into(), duration_ms: 0,
            rows: vec![], group: None, untracked: vec![],
        };
        let new = BTreeSet::from(["the-program".to_string()]);
        assert_eq!(cargo.keep_failures(&mut run, Some(0), &[&case], &["one"], "a", &new), ControlFlow::Continue(true));
        let members = &run.group.as_ref().unwrap().2;
        assert!(members.contains(&Row::new(WT, "folder/one", "fixed-hash")), "{members:?}");
        assert!(members.contains(&Row::new(WT, "folder/two", "fixed-hash")), "{members:?}");
        assert!(cargo.store.programs(cargo.reads.unwrap(), &case.id).is_empty());
        assert_eq!(cargo.notes(), ["the-program (inputs not known): results cover every tracked file for r:a/test/suite::one"]);
    });
}

#[test]
fn learn_inputs_widens_when_an_owned_program_has_no_metadata() {
    use cjin_cases::{RunnerConfig, TestCase};
    use std::collections::BTreeSet;

    crate::call_store::fixture::with_read_only_reads(Ok(None), |cargo| {
        let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
        let case = TestCase::parse("r:a/test/suite::one", &config).unwrap();
        let mut run = TestRun {
            leftovers: vec![], input_gap: 0, outcome: "fail".into(), reason: None, fault: None,
            why: String::new(), output: String::new(), duration_ms: 0, rows: vec![], group: None, untracked: vec![],
        };
        let new = BTreeSet::from(["outside/bin/the-program".to_string()]);
        assert_eq!(cargo.learn_inputs(&mut run, &[&case], "a", &new), Ok(new));
        assert!(cargo.store.programs(cargo.reads.unwrap(), &case.id).is_empty());
        assert_eq!(cargo.notes(), ["outside/bin/the-program (inputs not known): results cover every tracked file for r:a/test/suite::one"]);
    });
}

#[test]
fn reported_copies_do_not_carry_the_run_fault() {
    let run = TestRun {
        leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
        fault: Some(MetFault::new("cargo", "cargo test", "wait failed", "internal", Instant::now())),
        why: "wait failed".into(), output: String::new(), duration_ms: 30,
        rows: vec![], group: None, untracked: vec![],
    };
    let kept = Cargo::reported(&run, vec![Some(("fail".into(), "x".into())), None]);
    assert_eq!(kept.len(), 2);
    let first = kept[0].as_ref().unwrap();
    assert_eq!(first.outcome, "fail");
    assert_eq!(first.output, "x");
    assert!(first.fault.is_none());
    assert!(kept[1].is_none());
}
