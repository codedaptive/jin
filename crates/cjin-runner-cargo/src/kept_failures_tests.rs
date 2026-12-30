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
    after_learning_learned_with_fault_keeps_finished => 0,
    after_learning_unfaulted_keeps_failures => 1,
    after_learning_bounded_keeps_only_failures_with_fault_on_first => 2,
    after_learning_fatal_keeps_only_failures_with_run_fault_on_first => 3,
    after_learning_unfaulted_bounded_keeps_failures => 4,
    after_learning_never_started_keeps_only_failures_with_wait_fault => 5,
    after_learning_never_started_existing_fault_wins => 6,
    after_learning_never_started_unfaulted_keeps_failures => 7,
    after_learning_tool_fault_keeps_reported_failures => 8,
    after_learning_fatal_merges_kept_it_holds => 9,
}

fn after_learning_row(row: u8) {
    let fault = MetFault::new("cargo", "cargo test", "wait failed", "internal", Instant::now());
    let other = MetFault::new("cargo", "cargo test", "other", "internal", fault.met);
    let clock = Instant::now();
    let run = TestRun {
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
        evidence: Default::default(), build_records: Default::default(),
        leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
        fault: None, why: "wait failed".into(), output: "test a ... ok\ntest b ... FAILED\n".into(),
        duration_ms: Some(30), file_duration_ms: None, rows: vec![], group: None, untracked: vec![],
    };
    let reported = |outcome: &str, output: &str, fault: Option<MetFault>| TestRun {
        started: run.started, started_monotonic: run.started_monotonic,
        ended_at: run.ended_at, ended_monotonic: run.ended_monotonic,
        evidence: run.evidence.clone(), build_records: Default::default(),
        leftovers: vec![], input_gap: 0, outcome: outcome.into(), reason: Some(cjin_rows::Reason::Reported),
        fault, why: String::new(), output: output.into(), duration_ms: None, file_duration_ms: Some(30),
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
            None, Some(fail(Some(fault.clone()))), None,
        ])),
        3 => (Some(fault.clone()), Err(RunError::from(Ending::Fatal("lost".into()))),
            RunError::from(Ending::Fatal("lost".into())).with_kept(vec![
                None, Some(fail(Some(fault.clone()))), None,
            ])),
        4 => (None, Err(bounded()), bounded().with_kept(vec![None, Some(fail(None)), None])),
        5 => (Some(fault.clone()), Err(RunError::from(Ending::NeverStarted {
            message: "never".into(), stop: StopKind::Bound,
        })), RunError::from(Ending::Bounded {
            message: "never".into(), stop: StopKind::Bound,
        }).with_kept(vec![None, Some(fail(Some(fault.clone()))), None])),
        6 => (Some(fault.clone()), Err(RunError::from(Ending::NeverStarted {
            message: "never".into(), stop: StopKind::Bound,
        }).with_fault(Some(other.clone()))), RunError::from(Ending::Bounded {
            message: "never".into(), stop: StopKind::Bound,
        }).with_kept(vec![None, Some(fail(Some(fault.clone()))), None])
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
        let clock = Instant::now();
        let mut run = TestRun {
            started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
            ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
            evidence: Default::default(), build_records: Default::default(),
            leftovers: vec![], input_gap: 0, outcome: "fail".into(), reason: None,
            fault: None, why: String::new(), output: String::new(), duration_ms: Some(0), file_duration_ms: None,
            rows: vec![], group: None, untracked: vec![],
        };
        let new = BTreeSet::from(["the-program".to_string()]);
        assert_eq!(cargo.learn_inputs(&mut run, &[&case], "a", (&new, &mut Default::default())), Ok(new));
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
        let clock = Instant::now();
        let mut run = TestRun {
            started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
            ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
            evidence: Default::default(), build_records: Default::default(),
            leftovers: vec![], input_gap: 0, outcome: "pass".into(), reason: None, fault: None,
            why: String::new(), output: "test one ... ok\ntest result: ok. 1 passed; 0 failed".into(), duration_ms: Some(0), file_duration_ms: None,
            rows: vec![], group: None, untracked: vec![],
        };
        let new = BTreeSet::from(["the-program".to_string()]);
        assert_eq!(cargo.keep_failures(&mut run, Some(0), &[&case], &["one"], "a", (&new, &mut Default::default())), ControlFlow::Continue(true));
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
        let clock = Instant::now();
        let mut run = TestRun {
            started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
            ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
            evidence: Default::default(), build_records: Default::default(),
            leftovers: vec![], input_gap: 0, outcome: "fail".into(), reason: None, fault: None,
            why: String::new(), output: String::new(), duration_ms: Some(0), file_duration_ms: None, rows: vec![], group: None, untracked: vec![],
        };
        let new = BTreeSet::from(["outside/bin/the-program".to_string()]);
        assert_eq!(cargo.learn_inputs(&mut run, &[&case], "a", (&new, &mut Default::default())), Ok(new));
        assert!(cargo.store.programs(cargo.reads.unwrap(), &case.id).is_empty());
        assert_eq!(cargo.notes(), ["outside/bin/the-program (inputs not known): results cover every tracked file for r:a/test/suite::one"]);
    });
}

fn fatal_prepare_row(untold: bool) {
    use cjin_cases::{RunnerConfig, TestCase};
    use cjin_rows::{Row, WT};
    use std::{collections::BTreeSet, ops::ControlFlow};

    let tracked = BTreeSet::from(["unrelated".to_owned()]);
    crate::call_store::fixture::with_tracked_reads(Ok(None), &tracked, &[], |cargo| {
        let config = RunnerConfig { name: "r".into(), kind: "cargo".into(), roots: vec!["a".into()], program: None };
        let cases = ["a", "b"].map(|name| TestCase::parse(&format!("r:a/test/suite::{name}"), &config).unwrap());
        let fault = MetFault::new("test", "test suite", "run-fault", "internal", Instant::now());
        let clock = Instant::now();
        let mut run = TestRun { leftovers: vec![], input_gap: 0, outcome: "fail".into(), reason: None,
            started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
            ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
            evidence: Default::default(), build_records: Default::default(),
            fault: (!untold).then_some(fault.clone()), why: String::new(),
            output: "test a ... ok\ntest b ... FAILED\ntest result: FAILED. 1 passed; 1 failed; 0 ignored".into(),
            duration_ms: Some(10), file_duration_ms: None, rows: vec![], group: None, untracked: vec![] };
        let mut programs = BTreeSet::from(["a/bin/tool".to_owned()]);
        if untold { programs.insert("unknown-program".into()); }
        let mut prepares = 0;
        let result = Cargo::keep_failures_with(&mut run, Some(101), &[&cases[0], &cases[1]], &["a", "b"], |run, learned| {
            cargo.learn_inputs_with(run, learned, "a", &programs,
                |program| Ok((program == "a/bin/tool").then(|| vec![Row::new(WT, "a/src/main.rs", "fixed-hash")])),
                |told| {
                    prepares += 1;
                    assert_eq!(told, &BTreeSet::from(["a/bin/tool".to_owned()]));
                    Err(RunError::from(Ending::Fatal("prepare-broke".into())))
                })
        });
        assert_eq!(prepares, 1);
        if untold {
            assert_eq!(result, ControlFlow::Continue(true));
            assert_eq!(run.outcome, "fail");
            assert!(run.output.contains("test a ... ok"));
            assert!(run.group.as_ref().unwrap().2.contains(&Row::new(WT, "unrelated", "fixed-hash")));
            assert_eq!(cargo.notes().iter().filter(|line| line.contains("prepare-broke")).count(), 1);
        } else {
            let ControlFlow::Break(error) = result else { panic!("{result:?}") };
            assert!(error.kept[0].is_none(), "{error:?}");
            let failed = error.kept[1].as_ref().unwrap();
            assert_eq!(failed.outcome, "fail");
            assert_eq!(failed.fault.as_ref(), Some(&fault));
            assert!(error.faults.is_empty());
            assert_eq!(error.fatal_line().unwrap().matches("prepare-broke").count(), 1, "{error:?}");
            assert_eq!(cargo.notes().iter().filter(|line| line.contains("prepare-broke")).count(), 0);
        }
    });
}

macro_rules! fatal_prepare_rows {
    ($($name:ident => $untold:literal),* $(,)?) => {$ (
        #[test]
        fn $name() { fatal_prepare_row($untold); }
    )*};
}

fatal_prepare_rows! {
    fatal_prepare_keeps_only_failures_and_names_the_fault_once => false,
    fatal_prepare_with_an_untold_program_keeps_the_run_wide => true,
}

#[test]
fn reported_copies_do_not_carry_the_run_fault() {
    let clock = Instant::now();
    let run = TestRun {
        started: std::time::SystemTime::UNIX_EPOCH, started_monotonic: clock,
        ended_at: std::time::SystemTime::UNIX_EPOCH, ended_monotonic: clock,
        evidence: Default::default(), build_records: Default::default(),
        leftovers: vec![], input_gap: 0, outcome: "error".into(), reason: None,
        fault: Some(MetFault::new("cargo", "cargo test", "wait failed", "internal", Instant::now())),
        why: "wait failed".into(), output: String::new(), duration_ms: Some(12000), file_duration_ms: None,
        rows: vec![], group: None, untracked: vec![],
    };
    let kept = Cargo::reported(&run, vec![Some(("fail".into(), "x".into())), Some(("pass".into(), "y".into())), None]);
    assert_eq!(kept.len(), 3);
    let first = kept[0].as_ref().unwrap();
    assert_eq!(first.outcome, "fail");
    assert_eq!(first.output, "x");
    assert!(first.fault.is_none());
    assert_eq!(kept[1].as_ref().unwrap().outcome, "pass");
    assert!(kept[2].is_none());
    for result in kept.iter().flatten() {
        assert_eq!((result.duration_ms, result.file_duration_ms), (None, Some(12000)));
    }
}
