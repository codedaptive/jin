// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_launch::Launch;
use cjin_report::{LateFault, Report};
use cjin_runner::{Ending, MetFault, RunError, RunFault, StopKind, TestRun};
use cjin_runner::{Allowance, ChecksPassed, Permit, Unbounded};
use std::sync::atomic::AtomicUsize;
use std::sync::{Barrier, Mutex};
use std::time::{Instant, UNIX_EPOCH};
use store_memory::Memory;

#[path = "support/files_of.rs"]
mod files_of;
use files_of::files_of;
#[path = "support/limit_budget.rs"]
mod limit_budget;
use limit_budget::LimitBudget;

struct Row {
    count: usize,
    jobs: usize,
    one_launch: bool,
    errors: Vec<(&'static str, RunError)>,
    expected: Expected,
    ran: &'static [&'static str],
    pending: &'static [&'static str],
    stopped: Option<usize>,
    absent_finding: Option<&'static str>,
}

enum Expected {
    Exact(RunFault),
    Stopped(StopKind),
}

fn launch_run(row: Row) {
    let cases: Vec<_> = ["first", "second"].into_iter().take(row.count).map(|name| {
        let node = format!("tests/test_{name}.py::test_one");
        (TestCase { id: name.into(), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
    }).collect();
    let mut launch = Launch::default();
    let mut report = Report::default();
    let limit = LimitBudget(AtomicUsize::new(1));
    let permit = Allowance::new(if row.one_launch { &limit } else { &Unbounded }, &ChecksPassed);
    let barrier = (row.jobs == 2).then(|| Barrier::new(2));
    launch.files = files_of(&cases);
    let db = Memory::default();
    let result = launch.run(&db, &db, "test", &cases, &mut report, row.jobs, &permit, |_| (".".to_string(), None), |group| {
        permit.start(group)?;
        permit.started();
        if let Some(barrier) = &barrier { barrier.wait(); }
        if let Some((_, error)) = row.errors.iter().find(|(id, _)| *id == group[0].id) {
            return Err(error.clone());
        }
        Ok(group.iter().map(|_| TestRun {
            started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
            reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
            leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None, untracked: vec![], fault: None,
        }).collect())
    });
    match row.expected {
        Expected::Exact(fault) => assert_eq!(result, Err(fault)),
        Expected::Stopped(kind) => match result {
            Err(RunFault::Stopped(actual, _)) => assert_eq!(actual, kind),
            other => panic!("expected stopped {kind:?}, got {other:?}"),
        },
    }
    assert_eq!(report.ran.iter().map(|ran| ran.case.id.as_str()).collect::<Vec<_>>(), row.ran);
    let mut pending = report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>();
    pending.sort_unstable();
    let mut expected_pending = row.pending.to_vec();
    expected_pending.sort_unstable();
    assert_eq!(pending, expected_pending);
    if let Some(stopped) = row.stopped {
        assert_eq!(launch.stopped, stopped);
        assert!(report.faults.is_empty());
    }
    if let Some(message) = row.absent_finding {
        assert!(!report.findings.iter().any(|finding| finding.contains(message)));
    }
}

macro_rules! rows {
    ($($name:ident => $row:expr),+ $(,)?) => {
        $(#[test] fn $name() { launch_run($row); })+
    };
}

#[test]
fn bounded_kept_runs_preserve_late_fault() {
    let met = Instant::now();
    let fault = MetFault::new("swift", "swift test", "wait failed", "tool-failed", met);
    let started_monotonic = Instant::now();
    let run = |outcome: &str| TestRun {
        started: UNIX_EPOCH, started_monotonic, ended_at: UNIX_EPOCH, ended_monotonic: started_monotonic, evidence: Default::default(), build_records: Default::default(),
        reason: None, input_gap: 0, outcome: outcome.into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None, untracked: vec![], fault: None,
    };
    let bounded = |kept| Err(RunError::from(Ending::Bounded {
        message: "time".into(), stop: StopKind::Bound,
    }).with_kept(kept).with_fault(Some(fault.clone())));
    let mut failed = Vec::new();
    for (label, script, expected_ran) in [
        ("all kept", vec![bounded(vec![Some(run("pass")), Some(run("pass"))])], 2),
        ("retry kept", vec![Err(RunError::from(Ending::Partial).with_kept(vec![Some(run("fail")), None])),
            bounded(vec![Some(run("pass"))])], 2),
    ] {
        let result = std::panic::catch_unwind(|| {
            let cases: Vec<_> = ["first", "second"].into_iter().map(|id| {
                let node = format!("tests/test_same.py::test_{id}");
                (TestCase { id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
            }).collect();
            let script = Mutex::new(script.into_iter());
            let mut report = Report::default();
            let db = Memory::default();
            let _ = Launch { files: files_of(&cases), ..Launch::default() }.run(&db, &db, "test", &cases, &mut report, 1,
                &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |_| script.lock().unwrap().next().unwrap());
            assert_eq!(report.ran.len(), expected_ran, "{label}: saved runs");
            assert_eq!(report.late_faults.len(), 1, "{label}: late fault count");
            assert_eq!(report.late_faults[0], LateFault { fault: fault.fault.clone(), met }, "{label}: late fault");
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn pytest_file_cut_keeps_reported_failure_and_pending_sibling() {
    let cases: Vec<_> = ["first", "second"].into_iter().map(|name| {
        let node = format!("tests/test_same.py::test_{name}");
        (TestCase { id: format!("py:{node}"), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
    }).collect();
    let permit = Allowance::new(&Unbounded, &ChecksPassed);
    let groups = Mutex::new(Vec::new());
    let mut report = Report::default();
    let db = Memory::default();
    let result = Launch { files: files_of(&cases), ..Launch::default() }.run(
        &db, &db, "test", &cases, &mut report, 1, &permit, |_| (".".to_string(), None), |group| {
            groups.lock().unwrap().push(group.iter().map(|case| case.id.clone()).collect::<Vec<_>>());
            permit.start(group)?;
            permit.started();
            Err(RunError::from(Ending::Bounded { message: "file cut".into(), stop: StopKind::Bound }).with_kept(vec![
                Some(TestRun {
                    started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
                    reason: None, input_gap: 0, outcome: "fail".into(), why: String::new(), output: String::new(),
                    leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None,
                    untracked: vec![], fault: None,
                }),
                None,
            ]))
        },
    );
    assert_eq!(groups.into_inner().unwrap(), vec![vec!["py:tests/test_same.py::test_first", "py:tests/test_same.py::test_second"]]);
    assert_eq!(result, Err(RunFault::Stopped(StopKind::Bound, "file cut".into())));
    assert_eq!(report.ran.iter().map(|ran| (ran.case.id.as_str(), ran.outcome.as_str())).collect::<Vec<_>>(),
        vec![("py:tests/test_same.py::test_first", "fail")]);
    assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(),
        vec!["py:tests/test_same.py::test_second"]);
    assert_eq!(report.remaining, 1);
    assert_eq!(cjin_report::finish::exit_code(&report), 1);
}

#[test]
fn changed_input_keeps_reported_failure_and_pending_sibling() {
    use cjin_runner::Unkept;
    use cjin_store::{Observations, StoredOutcome};

    let cases: Vec<_> = ["first", "second"].into_iter().map(|id| {
        let node = format!("tests/test_same.py::test_{id}");
        (TestCase { id: id.into(), runner: "py".into(), kind: TestKind::Pytest { node } }, vec![])
    }).collect();
    let db = Memory::default();
    let permit = Allowance::new(&Unbounded, &ChecksPassed);
    let calls = AtomicUsize::new(0);
    let mut report = Report::default();
    let result = Launch { files: files_of(&cases), ..Launch::default() }.run(
        &db, &db, "test", &cases, &mut report, 1, &permit, |_| (".".to_string(), None),
        #[expect(clippy::result_large_err, reason = "Launch::run requires RunError by value")]
        |group| {
            assert_eq!(group.iter().map(|case| case.id.as_str()).collect::<Vec<_>>(), ["first", "second"]);
            calls.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            permit.start(group)?;
            permit.started();
            Err(RunError::from(Ending::Pending {
                message: "input changed".into(), fault: None, tracer_fault: false,
                unkept: Some(Unkept::Changed("tests/test_same.py".into())),
                retry_on_change: Some(vec![]), reads: vec![],
            }).with_kept(vec![Some(TestRun {
                started: UNIX_EPOCH, started_monotonic: Instant::now(), ended_at: UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
                reason: None, input_gap: 0, outcome: "fail".into(), why: String::new(), output: String::new(),
                leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None,
                untracked: vec![], fault: None,
            }), None]))
        },
    );
    assert_eq!(calls.load(std::sync::atomic::Ordering::SeqCst), 1);
    assert_eq!(result, Ok(()));
    assert_eq!(report.ran.iter().map(|ran| (ran.case.id.as_str(), ran.outcome.as_str())).collect::<Vec<_>>(),
        vec![("first", "fail")]);
    let result_id = &report.ran[0].result_id;
    assert!(!result_id.is_empty());
    let saved = db.observation_of(result_id).unwrap().unwrap();
    assert_eq!(saved.id, *result_id);
    assert_eq!(saved.test, "first");
    assert_eq!(saved.outcome, StoredOutcome::Result("fail".into()));
    assert_eq!(cjin_report::finish::exit_code(&report), 1);
    assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(), vec!["second"]);
    assert_eq!(report.remaining, 1);
}

rows! {
    build_ended_after_signal => Row {
        count: 1, jobs: 1, one_launch: false,
        errors: vec![("first", RunFault::Stopped(StopKind::Ended, "told to stop".into()).into())],
        expected: Expected::Stopped(StopKind::Ended),
        ran: &[], pending: &["first"], stopped: Some(1), absent_finding: None,
    },
    bounded_runner => Row {
        count: 1, jobs: 1, one_launch: false,
        errors: vec![("first", RunError::from(Ending::Bounded { message: "bound message".into(), stop: StopKind::Bound }).with_kept(vec![None]))],
        expected: Expected::Exact(RunFault::Stopped(StopKind::Bound, "bound message".into())),
        ran: &[], pending: &["first"], stopped: Some(1), absent_finding: Some("bound message"),
    },
    readiness_bound => Row {
        count: 2, jobs: 1, one_launch: true, errors: vec![],
        expected: Expected::Exact(RunFault::Stopped(StopKind::PassedOver, "the time left did not fit the tests left".into())),
        ran: &["first"], pending: &["second"], stopped: None, absent_finding: None,
    },
    readiness_no_is_passed_over => Row {
        count: 2, jobs: 1, one_launch: true,
        errors: vec![("first", RunError::from(Ending::Learned(vec!["app/bin/tool".into()])))],
        expected: Expected::Exact(RunFault::Stopped(StopKind::PassedOver, "the time left did not fit the tests left".into())),
        ran: &[], pending: &["first", "second"], stopped: Some(0), absent_finding: None,
    },
    told_outranks_bound => Row {
        count: 2, jobs: 1, one_launch: true,
        errors: vec![("first", RunError::from(Ending::Bounded { message: "told to stop".into(), stop: StopKind::Ended }).with_kept(vec![None])),
                     ("second", RunError::from(Ending::Bounded { message: "told to stop".into(), stop: StopKind::Ended }).with_kept(vec![None]))],
        expected: Expected::Stopped(StopKind::Ended),
        ran: &[], pending: &["first", "second"], stopped: None, absent_finding: None,
    },
    fatal_runner => Row {
        count: 1, jobs: 1, one_launch: false, errors: vec![("first", RunError::from(Ending::Fatal("boom".into())))],
        expected: Expected::Exact(RunFault::Failed("boom".into())),
        ran: &[], pending: &["first"], stopped: None, absent_finding: None,
    },
    fault_outranks_bound => Row {
        count: 2, jobs: 2, one_launch: false,
        errors: vec![("first", RunError::from(Ending::Bounded { message: "bound message".into(), stop: StopKind::Bound }).with_kept(vec![None])),
                     ("second", RunError::from(Ending::Fatal("boom".into())))],
        expected: Expected::Exact(RunFault::Failed("boom".into())),
        ran: &[], pending: &["first", "second"], stopped: Some(1), absent_finding: None,
    },
}
