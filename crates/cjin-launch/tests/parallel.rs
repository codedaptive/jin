// codechi:test rit
use cjin_launch::Launch;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Report;
use cjin_rows::{Row, WT};
use cjin_runner::{Ending, RunError, RunFault, StopKind, TestRun, Unkept};
use cjin_store::{History, Observations, RegistrationIndex};
use std::sync::{atomic::{AtomicUsize, Ordering::SeqCst}, Barrier};
use store_memory::Memory;
use cjin_runner::{Allowance, ChecksPassed, Permit};

#[path = "support/limit_budget.rs"]
mod limit_budget;
use limit_budget::LimitBudget;

#[path = "support/newest_read.rs"]
mod newest_read;
use newest_read::newest_read;
#[path = "support/files_of.rs"]
mod files_of;
use files_of::files_of;

fn cases() -> Vec<(TestCase, Vec<String>)> {
    (0..6).map(|i| {
        let node = i.to_string();
        let case = TestCase { id: format!("p:{i}"), runner: "p".into(), kind: TestKind::Pytest { node } };
        (case, vec!["new test".into()])
    }).collect()
}

fn response(case: &TestCase) -> Result<TestRun, RunError> {
    if case.id == "p:2" {
        return Err(RunError::unknown(&case.id));
    }
    Ok(completed(case))
}

fn completed(case: &TestCase) -> TestRun {
    TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: None, input_gap: 0,
        outcome: if case.id == "p:4" { "fail" } else { "pass" }.into(),
        output: case.id.clone(), why: String::new(), duration_ms: Some(1), file_duration_ms: None,
        leftovers: vec![format!("{}.tmp", case.id)],
        rows: vec![Row::new(WT, &case.id, "hash")], group: None,
        untracked: Vec::new(), fault: None,
    }
}

#[test]
fn concurrent_results_match_serial_even_with_a_pending_test() {
    let collect = |jobs| {
        let db = Memory::default();
        let mut launch = Launch::default();
        let mut report = Report::default();
        let barrier = Barrier::new(jobs);
        let active = AtomicUsize::new(0);
        let peak = AtomicUsize::new(0);
        launch.files = files_of(&cases());
        launch.run(&db, &db, "host", &cases(), &mut report, jobs, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
            let case = unit[0];
            peak.fetch_max(active.fetch_add(1, SeqCst) + 1, SeqCst);
            barrier.wait();
            if case.id == "p:0" {
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            active.fetch_sub(1, SeqCst);
            response(case).map(|run| vec![run])
        }).unwrap();
        assert_eq!(peak.load(SeqCst), jobs);
        report.ran.sort_by(|a, b| a.case.id.cmp(&b.case.id));
        report.pending.sort_by(|a, b| a.0.id.cmp(&b.0.id));
        report.findings.sort();
        for ran in &mut report.ran {
            ran.result_id.clear();
        }
        let ids: Vec<String> = cases().iter().map(|(case, _)| case.id.clone()).collect();
        let regs = db.registrations_of(&ids).unwrap();
        (report.json(), regs.by_test, regs.latest_key)
    };
    assert_eq!(collect(1), collect(3));
}

#[test]
fn an_edit_keeps_in_flight_results_and_later_launches() {
    let db = Memory::default();
    let mut report = Report::default();
    let barrier = Barrier::new(3);
    Launch { files: files_of(&cases()), ..Launch::default() }.run(&db, &db, "host", &cases(), &mut report, 3, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
        let case = unit[0];
        if case.id.as_str() <= "p:2" {
            barrier.wait();
        }
        if case.id == "p:1" {
            return Err(RunError::from(Ending::Pending {
                retry_on_change: Some(vec![Row::new(WT, "file", "after")]),
                message: "edited".into(), unkept: Some(Unkept::Changed("x".into())), tracer_fault: false, fault: None,
                reads: Vec::new(),
            }));
        }
        response(case).map(|run| vec![run])
    }).unwrap();
    assert_eq!(report.remaining, 1);
    assert_eq!(report.pending.iter().map(|p| p.0.id.as_str()).collect::<Vec<_>>(), ["p:1"]);
    let mut ran: Vec<&str> = report.ran.iter().map(|r| r.case.id.as_str()).collect();
    ran.sort();
    assert_eq!(ran, ["p:0", "p:2", "p:3", "p:4", "p:5"]);
    assert_eq!(report.ran.iter().find(|r| r.case.id == "p:2").unwrap().outcome, "error");
    let ids: Vec<String> = cases().iter().map(|(case, _)| case.id.clone()).collect();
    let observations = db.observations_of(&ids).unwrap();
    assert_eq!(observations.len(), 5);
    let index = db.registrations_of(&ids).unwrap().latest_key;
    let cjin_store::Newest::Usable(key) = &index["p:2"] else { panic!("p:2: newest unusable") };
    assert_eq!(newest_read("p:2", &observations[&("p:2".to_string(), key.clone())]).outcome, "error");
    assert_eq!(db.pending_of(&ids).unwrap()["p:1"], ("edited".into(), vec![Row::new(WT, "file", "after")]));
    assert_eq!(report.findings.len(), 6);
    assert!(report.findings.iter().any(|f| f == "x changed while p:1 ran; tests left: p:1 (1)."));
    assert!(!report.findings.iter().any(|f| f == "edited"));
    assert!(report.findings.iter().any(|f| f == "unknown test p:2"));
    assert!(report.findings.iter().any(|f| f.contains("p:0.tmp")));
}

#[test]
fn the_time_left_is_checked_for_each_launch() {
    let mut report = Report::default();
    let budget = LimitBudget(AtomicUsize::new(2));
    let permit = Allowance::new(&budget, &ChecksPassed);
    let db = Memory::default();
    let result = Launch { files: files_of(&cases()), ..Launch::default() }.run(&db, &db, "host", &cases(), &mut report, 3, &permit, |_| (".".to_string(), None), |unit| {
        permit.start(unit)?;
        permit.started();
        Ok(vec![completed(unit[0])])
    });
    assert!(matches!(result, Err(RunFault::Stopped(StopKind::PassedOver, _))));
    assert_eq!(report.ran.len(), 2);
    assert_eq!(report.remaining, 4);
}

#[test]
fn only_programs_seen_before_a_stop_are_learned() {
    use cjin_store::BuildReads;
    let db = Memory::default();
    let mut report = Report::default();
    let first = std::sync::atomic::AtomicBool::new(true);
    let result = Launch { files: files_of(&cases()[..3]), ..Launch::default() }.run(&db, &db, "host", &cases()[..3], &mut report, 1, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
        let case = unit[0];
        if case.id == "p:1" {
            return Err(RunError::from(Ending::Fatal("stop".into())));
        }
        if case.id == "p:2" || first.swap(false, SeqCst) {
            return Err(RunError::from(Ending::Learned(vec!["app/bin/tool".into()])));
        }
        response(case).map(|run| vec![run])
    });
    assert_eq!(result, Err(RunFault::Failed("stop".into())));
    assert_eq!(db.programs("p:0").unwrap(), ["app/bin/tool".into()].into());
    assert!(db.programs("p:2").unwrap().is_empty());
    assert_eq!(report.ran.len(), 1, "{}", report.text());
}

#[test]
fn a_finished_file_run_is_saved_while_an_earlier_one_still_runs() {
    let db = Memory::default();
    let mut report = Report::default();
    let seen = std::sync::atomic::AtomicBool::new(false);
    Launch { files: files_of(&cases()[..2]), ..Launch::default() }.run(&db, &db, "host", &cases()[..2], &mut report, 2, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
        let case = unit[0];
        if case.id == "p:0" {
            let until = std::time::Instant::now() + std::time::Duration::from_secs(5);
            while std::time::Instant::now() < until {
                if !db.observations_of(&["p:1".to_string()]).unwrap().is_empty() {
                    seen.store(true, SeqCst);
                    break;
                }
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        }
        response(case).map(|run| vec![run])
    }).unwrap();
    assert!(seen.load(SeqCst), "the second file's result waited for the first file's run to be saved");
    assert_eq!(report.ran.len(), 2);
}

#[test]
fn a_recurring_pending_keeps_the_listing_diagnosis_and_allows_parallel_peers() {
    let db = Memory::default();
    let mut cases = cases();
    let listing = cases.pop().unwrap();
    let mut report = Report {
        pending: vec![listing.clone()], refusal: Some("listing refused".into()), ..Default::default()
    };
    let inputs = vec![Row::new(WT, "switch", "on")];
    Launch { files: files_of(&cases), ..Launch::default() }.run(&db, &db, "host", &cases, &mut report, 3, &cjin_runner::Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed), |_| (".".to_string(), None), |unit| {
        let case = unit[0];
        if case.id == "p:2" {
            return Err(RunError::from(Ending::Pending {
                message: "left child".into(), unkept: None, tracer_fault: false, fault: None,
                retry_on_change: Some(inputs.clone()),
                reads: Vec::new(),
            }));
        }
        response(case).map(|run| vec![run])
    }).unwrap();
    assert_eq!(report.ran.len(), 4);
    assert_eq!(report.remaining, 2);
    assert_eq!(report.pending[0].0.id, listing.0.id);
    assert_eq!(report.pending[1].1, ["left child"]);
    assert_eq!(report.refusal.as_deref(), Some("listing refused"));
    assert!(report.findings.iter().any(|line| line == "left child"));
    assert_eq!(db.pending_of(&["p:2".to_string()]).unwrap()["p:2"], ("left child".into(), inputs));
}

#[path = "parallel/exclusive.rs"]
mod exclusive;
