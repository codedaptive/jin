// codechi:test rit
use cjin_launch::Launch;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Report;
use cjin_runner::{Ending, RunError, RunFault, StopKind, TestRun, Unkept};
use std::sync::Mutex;
use store_memory::Memory;
use cjin_runner::{Allowance, Budget, ChecksPassed, Permit};
use std::sync::atomic::AtomicUsize;
use std::time::Duration;

#[path = "support/limit_budget.rs"]
mod limit_budget;
use limit_budget::LimitBudget;

struct TrackingBudget(Mutex<Vec<Duration>>);
impl Budget for TrackingBudget {
    fn fits(&self, need: Duration) -> bool { self.0.lock().unwrap().push(need); true }
    fn spend(&self) {}
}

#[path = "support/files_of.rs"]
mod files_of;
use files_of::files_of;

fn case(file: &str, index: usize) -> (TestCase, Vec<String>) {
    let node = format!("{file}::test_{index}");
    (TestCase { id: format!("p:{node}"), runner: "p".into(), kind: TestKind::Pytest { node } }, vec![])
}

#[test]
fn configured_cases_and_incomplete_file_reports_use_individual_launches() {
    let mut launch = Launch::default();
    launch.per_case.insert("solo.py".into());
    let units = [case("pair.py", 1), case("pair.py", 2), case("solo.py", 1), case("solo.py", 2)];
    let mut report = Report::default();
    let calls = Mutex::new(Vec::new());
    launch.files = files_of(&units);
    let db = Memory::default();
    launch.run(&db, &db, "test", &units, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |group| {
        calls.lock().unwrap().push(group.len());
        if group.len() > 1 { return Err(RunError::unknown(&group[0].id)); }
        Ok(vec![passed()])
    }).unwrap();
    assert_eq!(calls.into_inner().unwrap(), [2, 1, 1, 1, 1]);
    assert_eq!(report.ran.len(), 4);
}

fn passed() -> TestRun {
    TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None,
        untracked: Vec::new(), fault: None,
    }
}

#[test]
fn time_running_out_during_a_retry_keeps_a_later_completed_file_with_its_own_id() {
    let cases = [case("a.py", 1), case("a.py", 2), case("b.py", 1)];
    let mut report = Report::default();
    let budget = LimitBudget(AtomicUsize::new(3));
    let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
    let both = std::sync::Barrier::new(2);
    let db = Memory::default();
    let result = Launch { files: files_of(&cases), ..Launch::default() }.run(&db, &db, "host", &cases, &mut report, 2, &permit, |_| (".".to_string(), None), |group| {
        permit.start(group)?;
        permit.started();
        if group.len() == 2 {
            both.wait();
            return Err(RunError::unknown(&group[0].id));
        }
        if group[0].file() == "b.py" { both.wait(); }
        Ok(vec![passed()])
    });
    assert!(matches!(result, Err(RunFault::Stopped(StopKind::PassedOver, _))));
    let mut ran: Vec<&String> = report.ran.iter().map(|r| &r.case.id).collect();
    ran.sort();
    assert_eq!(ran, [&cases[0].0.id, &cases[2].0.id]);
    assert_eq!(report.pending, [cases[1].clone()]);
}

#[test]
fn an_edit_in_a_file_leaves_every_test_its_run_held_and_the_launches_go_on() {
    use cjin_rows::{Row, WT};
    use cjin_store::{History, Observations};

    let cases = [case("pair.py", 1), case("pair.py", 2), case("later.py", 1)];
    let reader = &cases[0].0;
    let inputs = vec![Row::new(WT, "input", "after")];
    let db = Memory::default();
    let mut report = Report::default();
    let mut launch = Launch::default();
    let calls = Mutex::new(Vec::new());
    launch.files = files_of(&cases);
    launch.run(&db, &db, "host", &cases, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
        calls.lock().unwrap().push(unit.len());
        if unit.contains(&reader) {
            return Err(RunError::from(Ending::Pending {
                message: "edited".into(), fault: None, tracer_fault: false, unkept: Some(Unkept::Changed("x".into())),
                retry_on_change: Some(inputs.clone()),
                reads: Vec::new(),
            }));
        }
        Ok(vec![passed()])
    }).unwrap();

    assert_eq!(calls.into_inner().unwrap(), [2, 1]);
    assert!(!report.findings.iter().any(|line| line == "edited"));
    assert_eq!(report.pending, [
        (cases[0].0.clone(), vec!["edited".into()]),
        (cases[1].0.clone(), vec!["edited".into()]),
    ]);
    let ids: Vec<String> = cases.iter().map(|(case, _)| case.id.clone()).collect();
    let pending = db.pending_of(&ids[..2]).unwrap();
    for id in &ids[..2] {
        assert_eq!(pending[id], ("edited".into(), inputs.clone()));
    }
    assert_eq!(report.ran.iter().map(|r| &r.case.id).collect::<Vec<_>>(), [&cases[2].0.id]);
    assert_eq!(db.observations_of(&ids).unwrap().len(), 1);
    assert_eq!(report.unkept_line.as_deref(), Some(
        "x changed while p:pair.py::test_1 ran; tests left: p:pair.py::test_1, p:pair.py::test_2 (2)."
    ));
    assert_eq!(report.findings.iter().filter(|line| line.as_str() ==
        "x changed while p:pair.py::test_1 ran; tests left: p:pair.py::test_1, p:pair.py::test_2 (2)."
    ).count(), 1);
}

#[test]
fn r61_a_launch_needs_its_stored_durations_and_a_file_with_none_needs_no_time() {
    let mut launch = Launch::default();
    let units = [case("pair.py", 1), case("pair.py", 2), case("new.py", 1)];
    launch.durations = units[..2].iter().map(|(c, _)| (c.id.clone(), 10)).collect();
    let mut report = Report::default();
    launch.files = files_of(&units);
    let budget = TrackingBudget(Mutex::new(Vec::new()));
    let asks = Mutex::new(Vec::new());
    let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
    assert!(permit.start(&[]).is_ok());
    budget.0.lock().unwrap().clear();
    let db = Memory::default();
    launch.run(&db, &db, "test", &units, &mut report, 1, &permit, |_| (".".to_string(), None), |group| {
        permit.start(group)?;
        asks.lock().unwrap().push((
            group.iter().map(|case| case.id.clone()).collect::<Vec<_>>(),
            std::mem::take(&mut *budget.0.lock().unwrap()),
        ));
        permit.started();
        Ok(group.iter().map(|_| passed()).collect())
    }).unwrap();
    assert_eq!(permit.count(), 2);
    assert_eq!(asks.into_inner().unwrap(), [
        (vec!["p:pair.py::test_1".to_string(), "p:pair.py::test_2".to_string()], vec![Duration::from_millis(20), Duration::from_millis(20)]),
        (vec!["p:new.py::test_1".to_string()], vec![Duration::ZERO, Duration::ZERO]),
    ]);
    assert!(budget.0.into_inner().unwrap().is_empty());
}

#[test]
fn a_failure_a_grouped_run_reported_is_kept_when_the_group_is_retried_one_by_one() {
    let mut launch = Launch::default();
    let units = [case("pair.py", 1), case("pair.py", 2)];
    let mut report = Report::default();
    let calls = Mutex::new(Vec::new());
    launch.files = files_of(&units);
    let db = Memory::default();
    launch.run(&db, &db, "test", &units, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |group| {
        calls.lock().unwrap().push(group.iter().map(|c| c.id.clone()).collect::<Vec<_>>());
        if group.len() > 1 {
            return Err(RunError::from(Ending::Partial).with_kept(vec![Some(TestRun { outcome: "fail".into(), ..passed() }), None]));
        }
        Ok(vec![passed()])
    }).unwrap();
    assert_eq!(calls.into_inner().unwrap(), [vec![units[0].0.id.clone(), units[1].0.id.clone()], vec![units[1].0.id.clone()]]);
    let outcomes: Vec<(&str, &str)> = report.ran.iter().map(|r| (r.case.id.as_str(), r.outcome.as_str())).collect();
    assert_eq!(outcomes, [(units[0].0.id.as_str(), "fail"), (units[1].0.id.as_str(), "pass")]);
}

fn unknown_once_started<'a, T: 'a, E: From<RunError> + 'a>(
    permit: &'a dyn Permit, calls: &'a Mutex<Vec<usize>>,
) -> impl Fn(&[&TestCase]) -> Result<T, E> + Sync + 'a {
    move |group| {
        permit.start(group)?;
        permit.started();
        calls.lock().unwrap().push(group.len());
        Err(RunError::unknown(&group[0].id).into())
    }
}

#[test]
fn grouped_unknown_does_not_blame_a_case_when_the_bound_stops_retries() {
    use cjin_store::Observations;

    let units = [case("g.py", 1), case("g.py", 2)];
    let store = Memory::default();
    let mut report = Report::default();
    let budget = LimitBudget(AtomicUsize::new(1));
    let permit = Allowance::new(&budget, &ChecksPassed);
    let calls = Mutex::new(Vec::new());
    let result = Launch { files: files_of(&units), ..Launch::default() }.run(
        &store, &store, "test", &units, &mut report, 1, &permit, |_| (".".to_string(), None), unknown_once_started(&permit, &calls),
    );
    assert!(matches!(result, Err(RunFault::Stopped(StopKind::PassedOver, _))));
    assert_eq!(calls.into_inner().unwrap(), [2]);
    assert_eq!(report.pending, units);
    assert!(report.ran.is_empty());
    for (case, _) in &units {
        assert!(report.findings.iter().all(|line| !line.contains(&case.id)));
        assert!(report.stop_line.as_deref().is_none_or(|line| !line.contains(&case.id)));
    }
    assert!(store.observations_of(&[units[0].0.id.clone(), units[1].0.id.clone()]).unwrap().is_empty());
}

#[test]
fn a_reported_failure_is_kept_when_the_bound_stops_the_retries() {
    let units = [case("g.py", 1), case("g.py", 2), case("g.py", 3)];
    let mut launch = Launch::default();
    let mut report = Report::default();
    let budget = LimitBudget(AtomicUsize::new(1));
    let permit = Allowance::new(&budget, &ChecksPassed);
    launch.files = files_of(&units);
    let db = Memory::default();
    let result = launch.run(&db, &db, "test", &units, &mut report, 1, &permit, |_| (".".to_string(), None), |group| {
        permit.start(group)?;
        permit.started();
        if group.len() > 1 {
            return Err(RunError::from(Ending::Partial).with_kept(vec![None, Some(TestRun { outcome: "fail".into(), ..passed() }), None]));
        }
        Ok(vec![passed()])
    });
    assert!(matches!(result, Err(RunFault::Stopped(StopKind::PassedOver, _))));
    let outcomes: Vec<(&str, &str)> = report.ran.iter().map(|r| (r.case.id.as_str(), r.outcome.as_str())).collect();
    assert_eq!(outcomes, [(units[1].0.id.as_str(), "fail")], "the reported failure was lost: {:?}", report.pending);
    assert_eq!(report.pending.len(), 2);
}

#[test]
fn a_cargo_file_over_the_limit_with_nothing_kept_is_retried_one_by_one() {
    use cjin_rows::Reason;
    use cjin_store::{Observations, Recorded};

    let cargo = |name: &str| (TestCase {
        id: format!("c:pkg/test/slow::{name}"), runner: "c".into(),
        kind: TestKind::Cargo { root: "pkg".into(), kind: "test".into(), target: "slow".into(), name: name.into() },
    }, vec![]);
    let units = [cargo("over"), cargo("quick")];
    let ids = [units[0].0.id.clone(), units[1].0.id.clone()];
    let db = Memory::default();
    let mut launch = Launch::default();
    let mut report = Report::default();
    let calls = Mutex::new(Vec::new());
    launch.files = files_of(&units);
    launch.run(&db, &db, "test", &units, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |group| {
        calls.lock().unwrap().push(group.iter().map(|c| c.id.clone()).collect::<Vec<_>>());
        if group.len() > 1 { return Err(RunError::unknown(&group[0].id)); }
        if group[0].id == ids[0] {
            return Ok(vec![TestRun {
                outcome: "error".into(), reason: Some(Reason::Limit), output: cjin_runner::slow_test(None), ..passed()
            }]);
        }
        Ok(vec![passed()])
    }).unwrap();
    assert_eq!(calls.into_inner().unwrap(), [ids.to_vec(), vec![ids[0].clone()], vec![ids[1].clone()]]);
    let ran: Vec<_> = report.ran.iter().map(|r| (r.case.id.as_str(), r.outcome.as_str(), r.reason.clone())).collect();
    assert_eq!(ran, [(ids[0].as_str(), "error", Some(Reason::Limit)), (ids[1].as_str(), "pass", None)]);
    let mut stored: Vec<_> = db.observations_of(&ids).unwrap().into_iter()
        .flat_map(|((test, _), records)| records.into_iter().map(move |record| match record {
            Recorded::Read(seen) => (test.clone(), seen.outcome, seen.reason),
            Recorded::Damaged(damaged) => panic!("{test}: {damaged:?}"),
        }))
        .collect();
    stored.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(stored, [
        (ids[0].clone(), "error".to_string(), Some(Reason::Limit)),
        (ids[1].clone(), "pass".to_string(), None),
    ]);
    assert!(report.pending.is_empty(), "{:?}", report.pending);
}

#[test]
fn a_reported_failure_is_kept_after_a_fatal_retry_before_it() {
    let units = [case("g.py", 1), case("g.py", 2)];
    let mut launch = Launch::default();
    let mut report = Report::default();
    launch.files = files_of(&units);
    let db = Memory::default();
    let result = launch.run(&db, &db, "test", &units, &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |group| {
        if group.len() > 1 {
            return Err(RunError::from(Ending::Partial).with_kept(vec![None, Some(TestRun { outcome: "fail".into(), ..passed() })]));
        }
        Err(RunError::from(Ending::Fatal("the machine ran out of disk".into())))
    });
    assert_eq!(result, Err(RunFault::Failed("the machine ran out of disk".into())));
    let outcomes: Vec<(&str, &str)> = report.ran.iter().map(|r| (r.case.id.as_str(), r.outcome.as_str())).collect();
    assert_eq!(outcomes, [(units[1].0.id.as_str(), "fail")], "the reported failure was lost: {:?}", report.pending);
}
