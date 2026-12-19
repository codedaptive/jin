// codechi:test rit
//! The worker queue must isolate incomplete launches.
use cjin_launch::Launch;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Report;
use cjin_runner::{RunError, TestRun};
use std::sync::Mutex;
use store_memory::Memory;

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
    launch.run(&Memory::default(), "test", &units, &mut report, 1, |_| true, |group| {
        calls.lock().unwrap().push(group.len());
        if group.len() > 1 { return Err(RunError::unknown(&group[0].id)); }
        Ok(vec![passed()])
    }).unwrap();
    assert_eq!(calls.into_inner().unwrap(), [2, 1, 1, 1, 1]);
    assert_eq!(report.ran.len(), 4);
}

fn passed() -> TestRun {
    TestRun {
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: 1, rows: vec![], group: None,
    }
}

#[test]
fn time_running_out_during_a_retry_keeps_a_later_completed_file_with_its_own_id() {
    let cases = [case("a.py", 1), case("a.py", 2), case("b.py", 1)];
    let mut report = Report::default();
    let permits = std::sync::atomic::AtomicI32::new(3);
    let both = std::sync::Barrier::new(2);
    Launch::default().run(&Memory::default(), "host", &cases, &mut report, 2, |_| {
        permits.fetch_sub(1, std::sync::atomic::Ordering::SeqCst) > 0
    }, |group| {
        if group.len() == 2 {
            both.wait();
            return Err(RunError::unknown(&group[0].id));
        }
        if group[0].file() == "b.py" { both.wait(); }
        Ok(vec![passed()])
    }).unwrap();
    let mut ran: Vec<&String> = report.ran.iter().map(|r| &r.case.id).collect();
    ran.sort();
    assert_eq!(ran, [&cases[0].0.id, &cases[2].0.id]);
    assert_eq!(report.pending, [cases[1].clone()]);
}

#[test]
fn an_edit_in_a_file_holds_only_its_reader_and_the_launches_go_on() {
    use cjin_rows::{Row, WT};
    use cjin_store::{History, Observations};

    let cases = [case("pair.py", 1), case("pair.py", 2), case("later.py", 1)];
    let reader = &cases[0].0;
    let inputs = vec![Row::new(WT, "input", "after")];
    let db = Memory::default();
    let mut report = Report::default();
    let mut launch = Launch::default();
    let calls = Mutex::new(Vec::new());
    launch.run(&db, "host", &cases, &mut report, 1, |_| true, |unit| {
        calls.lock().unwrap().push(unit.len());
        if unit.contains(&reader) {
            return Err(RunError::Pending {
                message: "edited".into(), fault: None, tracer_fault: false, tree_changed: true,
                retry_on_change: Some(inputs.clone()),
                reads: Vec::new(),
            });
        }
        Ok(vec![passed()])
    }).unwrap();

    assert_eq!(calls.into_inner().unwrap(), [2, 1, 1, 1]);
    assert_eq!(launch.refused, 0);
    assert!(report.findings.iter().any(|line| line == "edited"));
    assert_eq!(report.pending, [(reader.clone(), vec!["edited".into()])]);
    assert_eq!(db.pending_of(std::slice::from_ref(&reader.id)).unwrap()[&reader.id], ("edited".into(), inputs));
    assert_eq!(report.ran.iter().map(|r| &r.case.id).collect::<Vec<_>>(), [&cases[1].0.id, &cases[2].0.id]);
    let ids: Vec<String> = cases.iter().map(|(case, _)| case.id.clone()).collect();
    assert_eq!(db.observations_of(&ids).unwrap().len(), 2);
}

/// Ruling 61: a launch is asked for the time its tests' stored durations give, and a file with none asks for none, so
/// it is launched whenever time remains; Jin never assumes 30 seconds for each test.
#[test]
fn r61_a_launch_needs_its_stored_durations_and_a_file_with_none_needs_no_time() {
    let mut launch = Launch::default();
    let units = [case("pair.py", 1), case("pair.py", 2), case("new.py", 1)];
    launch.durations = units[..2].iter().map(|(c, _)| (c.id.clone(), 10)).collect();
    let mut report = Report::default();
    let asked = Mutex::new(Vec::new());
    launch.run(&Memory::default(), "test", &units, &mut report, 1, |need| {
        asked.lock().unwrap().push(need);
        true
    }, |group| Ok(group.iter().map(|_| passed()).collect())).unwrap();
    assert_eq!(asked.into_inner().unwrap(), [std::time::Duration::ZERO, std::time::Duration::from_millis(20)]);
}

/// The k9 review (cargo, a slow group retried test by test): a failure the grouped run reported is kept, and only the
/// tests it could not certify run again alone, so a retry that passes never loses the failure.
#[test]
fn a_failure_a_grouped_run_reported_is_kept_when_the_group_is_retried_one_by_one() {
    let mut launch = Launch::default();
    let units = [case("pair.py", 1), case("pair.py", 2)];
    let mut report = Report::default();
    let calls = Mutex::new(Vec::new());
    launch.run(&Memory::default(), "test", &units, &mut report, 1, |_| true, |group| {
        calls.lock().unwrap().push(group.iter().map(|c| c.id.clone()).collect::<Vec<_>>());
        if group.len() > 1 {
            return Err(RunError::Partial(vec![Some(TestRun { outcome: "fail".into(), ..passed() }), None]));
        }
        Ok(vec![passed()])
    }).unwrap();
    assert_eq!(calls.into_inner().unwrap(), [vec![units[0].0.id.clone(), units[1].0.id.clone()], vec![units[1].0.id.clone()]]);
    let outcomes: Vec<(&str, &str)> = report.ran.iter().map(|r| (r.case.id.as_str(), r.outcome.as_str())).collect();
    assert_eq!(outcomes, [(units[0].0.id.as_str(), "fail"), (units[1].0.id.as_str(), "pass")]);
}

/// Ruling 73: a failure a grouped run reported is stored though the bound turns down the retry of a sibling before it.
#[test]
fn a_reported_failure_is_kept_when_the_bound_stops_the_retries() {
    let units = [case("g.py", 1), case("g.py", 2), case("g.py", 3)];
    let mut launch = Launch::default();
    let mut report = Report::default();
    let launches = std::sync::atomic::AtomicUsize::new(0);
    let ready = |_| launches.load(std::sync::atomic::Ordering::SeqCst) == 0;
    launch.run(&Memory::default(), "test", &units, &mut report, 1, ready, |group| {
        launches.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        if group.len() > 1 {
            return Err(RunError::Partial(vec![None, Some(TestRun { outcome: "fail".into(), ..passed() }), None]));
        }
        Ok(vec![passed()])
    }).unwrap();
    let outcomes: Vec<(&str, &str)> = report.ran.iter().map(|r| (r.case.id.as_str(), r.outcome.as_str())).collect();
    assert_eq!(outcomes, [(units[1].0.id.as_str(), "fail")], "the reported failure was lost: {:?}", report.pending);
    assert_eq!(report.pending.len(), 2);
}

/// k11 review, list two (ruling 73): when the retry of a test before it fails in a way that stops every launch, a failure
/// the grouped run reported is still stored.
#[test]
fn a_reported_failure_is_kept_after_a_fatal_retry_before_it() {
    let units = [case("g.py", 1), case("g.py", 2)];
    let mut launch = Launch::default();
    let mut report = Report::default();
    let result = launch.run(&Memory::default(), "test", &units, &mut report, 1, |_| true, |group| {
        if group.len() > 1 {
            return Err(RunError::Partial(vec![None, Some(TestRun { outcome: "fail".into(), ..passed() })]));
        }
        Err(RunError::Fatal("the machine ran out of disk".into()))
    });
    assert!(result.is_err());
    let outcomes: Vec<(&str, &str)> = report.ran.iter().map(|r| (r.case.id.as_str(), r.outcome.as_str())).collect();
    assert_eq!(outcomes, [(units[1].0.id.as_str(), "fail")], "the reported failure was lost: {:?}", report.pending);
}
