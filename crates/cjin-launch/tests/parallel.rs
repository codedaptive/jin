// codechi:test rit
//! Compare the serial and concurrent paths with identical test responses.
use cjin_launch::Launch;
use cjin_cases::{TestCase, TestKind};
use cjin_report::Report;
use cjin_rows::{Row, WT};
use cjin_runner::{RunError, TestRun};
use cjin_store::{History, Observations, RegistrationIndex};
use std::sync::{atomic::{AtomicUsize, Ordering::SeqCst}, Barrier};
use store_memory::Memory;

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
    Ok(TestRun {
        input_gap: 0,
        outcome: if case.id == "p:4" { "fail" } else { "pass" }.into(),
        output: case.id.clone(), why: String::new(), duration_ms: 1,
        leftovers: vec![format!("{}.tmp", case.id)],
        rows: vec![Row::new(WT, &case.id, "hash")], group: None,
    })
}

#[test]
fn concurrent_results_match_serial_in_plan_order_even_with_a_refusal() {
    let collect = |jobs| {
        let db = Memory::default();
        let mut launch = Launch::default();
        let mut report = Report::default();
        let barrier = Barrier::new(jobs);
        let active = AtomicUsize::new(0);
        let peak = AtomicUsize::new(0);
        launch.run(&db, "host", &cases(), &mut report, jobs, |_| true, |unit| {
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
    Launch::default().run(&db, "host", &cases(), &mut report, 3, |_| true, |unit| {
        let case = unit[0];
        if case.id.as_str() <= "p:2" {
            barrier.wait();
        }
        if case.id == "p:1" {
            return Err(RunError::Pending {
                retry_on_change: Some(vec![Row::new(WT, "file", "after")]),
                message: "edited".into(), tree_changed: true, tracer_fault: false, fault: None,
            });
        }
        response(case).map(|run| vec![run])
    }).unwrap();
    assert_eq!(report.remaining, 2); // The editor and the unknown test.
    assert_eq!(report.ran.iter().map(|r| r.case.id.as_str()).collect::<Vec<_>>(), ["p:0", "p:3", "p:4", "p:5"]);
    let ids: Vec<String> = cases().iter().map(|(case, _)| case.id.clone()).collect();
    assert_eq!(db.observations_of(&ids).unwrap().len(), 4);
    assert_eq!(db.pending_of(&ids).unwrap()["p:1"], ("edited".into(), vec![Row::new(WT, "file", "after")]));
    assert_eq!(report.findings.len(), 4);
    assert!(report.findings[0].contains("p:0.tmp"));
}

#[test]
fn the_time_left_is_checked_for_each_launch() {
    let mut report = Report::default();
    let permits = std::sync::atomic::AtomicI32::new(2);
    Launch::default().run(&Memory::default(), "host", &cases(), &mut report, 3, |_| {
        permits.fetch_sub(1, std::sync::atomic::Ordering::SeqCst) > 0
    }, |unit| response(unit[0]).map(|run| vec![run])).unwrap();
    assert_eq!(report.ran.len(), 2);
    assert_eq!(report.remaining, 4);
}

#[test]
fn only_programs_seen_before_a_stop_are_learned() {
    use cjin_store::BuildReads;
    let db = Memory::default();
    let mut report = Report::default();
    let barrier = Barrier::new(3);
    let result = Launch::default().run(&db, "host", &cases()[..3], &mut report, 3, |_| true, |unit| {
        let case = unit[0];
        barrier.wait();
        if case.id == "p:1" {
            return Err(RunError::Fatal("stop".into()));
        }
        Err(RunError::Learned(vec!["app/bin/tool".into()]))
    });
    assert_eq!(result, Err("stop".into()));
    assert_eq!(db.programs("p:0").unwrap(), ["app/bin/tool".into()].into());
    assert!(db.programs("p:2").unwrap().is_empty());
    assert_eq!(report.pending[0].1, ["program tool is now built under the tracer; prove again"]);
}

#[test]
fn a_recurring_refusal_keeps_the_listing_diagnosis_and_allows_parallel_peers() {
    let db = Memory::default();
    let mut cases = cases();
    let listing = cases.pop().unwrap();
    let mut report = Report {
        pending: vec![listing.clone()], refusal: Some("listing refused".into()), ..Default::default()
    };
    let inputs = vec![Row::new(WT, "switch", "on")];
    Launch::default().run(&db, "host", &cases, &mut report, 3, |_| true, |unit| {
        let case = unit[0];
        if case.id == "p:2" {
            return Err(RunError::Pending {
                message: "left child".into(), tree_changed: false, tracer_fault: false, fault: None,
                retry_on_change: Some(inputs.clone()),
            });
        }
        response(case).map(|run| vec![run])
    }).unwrap();
    assert_eq!(report.ran.len(), 4);
    assert_eq!(report.remaining, 2);
    assert_eq!(report.pending[0].0.id, listing.0.id);
    assert_eq!(report.pending[1].1, ["left child"]);
    assert_eq!(report.refusal.as_deref(), Some("listing refused\nleft child"));
    assert_eq!(db.pending_of(&["p:2".to_string()]).unwrap()["p:2"], ("left child".into(), inputs));
}

#[path = "parallel/exclusive.rs"]
mod exclusive;
