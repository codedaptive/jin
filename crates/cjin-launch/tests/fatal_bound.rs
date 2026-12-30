// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_launch::Launch;
use cjin_report::Report;
use cjin_runner::{Allowance, ChecksPassed, Ending, MetFault, RunError, RunFault, StopKind, Unbounded};
use std::time::{Duration, Instant};
use store_memory::Memory;

#[path = "support/files_of.rs"]
mod files_of;
use files_of::files_of;

#[test]
fn fatal_is_ranked_by_when_it_was_met() {
    let deadline = Instant::now() + Duration::from_secs(2);
    cjin_runner::bound_invocation(deadline);
    std::thread::scope(|scope| {
        let handles: Vec<_> = [
            ("before", deadline - Duration::from_millis(1), true),
            ("at", deadline, false),
            ("after", deadline + Duration::from_millis(1), false),
        ].into_iter().map(|(label, met, early)| {
            scope.spawn(move || {
                let node = "test_a.py::test_a".to_string();
                let cases = [(TestCase { id: format!("p:{node}"), runner: "p".into(),
                    kind: TestKind::Pytest { node } }, vec![])];
                let mut launch = Launch { files: files_of(&cases), ..Launch::default() };
                let mut report = Report::default();
                let permit = Allowance::new(&Unbounded, &ChecksPassed);
                let fault = MetFault::new("pytest", "pytest", "runner failed", "internal", met);
                let error = RunError { faults: vec![fault], ..RunError::from(Ending::Fatal("4:runner failed".into())) };
                let line = error.fatal_line().unwrap();
                let db = Memory::default();
                let result = launch.run(&db, &db, "test", &cases, &mut report, 1, &permit,
                    |_| (".".into(), None), |_| {
                        std::thread::sleep(deadline.saturating_duration_since(Instant::now()));
                        Err(error.clone())
                    });
                if early {
                    assert_eq!(result, Err(RunFault::Failed(line)), "{label}");
                    assert!(matches!(launch.end, Some(RunFault::Stopped(StopKind::Bound, _))), "{label}");
                } else {
                    assert!(matches!(result, Err(RunFault::Stopped(StopKind::Bound, _))), "{label}: {result:?}");
                    assert!(report.faults.iter().any(|fault| fault.reason == "internal"), "{label}");
                }
            })
        }).collect();
        for handle in handles { handle.join().unwrap(); }
    });
}

#[test]
fn a_fatal_without_a_met_fault_keeps_the_moment_the_runner_handed_it_back() {
    if std::env::var_os("CJIN_TEST_FATAL_MOMENT_CHILD").is_none() {
        let status = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "a_fatal_without_a_met_fault_keeps_the_moment_the_runner_handed_it_back", "--nocapture"])
            .env("CJIN_TEST_FATAL_MOMENT_CHILD", "1")
            .status().unwrap();
        assert!(status.success(), "isolated moment case failed");
        return;
    }
    let deadline = Instant::now() + Duration::from_secs(2);
    cjin_runner::bound_invocation(deadline);
    let cases: Vec<_> = ["a", "b"].into_iter().map(|name| {
        let node = format!("test_{name}.py::test_{name}");
        (TestCase { id: format!("p:{node}"), runner: name.into(), kind: TestKind::Pytest { node } }, vec![])
    }).collect();
    let mut launch = Launch { files: files_of(&cases), ..Launch::default() };
    let mut report = Report::default();
    let permit = Allowance::new(&Unbounded, &ChecksPassed);
    let publishing = std::sync::atomic::AtomicBool::new(false);
    let returned = std::sync::Mutex::new(None);
    let text = "4:runner failed\ntool fault: internal; slower path: the tests run by their own tool, without Jin";
    let db = Memory::default();
    let result = launch.run(&db, &db, "test", &cases, &mut report, 2, &permit,
        |_| {
            publishing.store(true, std::sync::atomic::Ordering::SeqCst);
            std::thread::sleep(deadline.saturating_duration_since(Instant::now()) + Duration::from_millis(50));
            (".".into(), None)
        },
        |unit| {
            if unit[0].runner == "a" {
                return Ok(vec![cjin_runner::TestRun {
                    started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(),
                    ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
                    reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
                    leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None, untracked: Vec::new(), fault: None,
                }]);
            }
            while !publishing.load(std::sync::atomic::Ordering::SeqCst) { std::thread::yield_now(); }
            *returned.lock().unwrap() = Some(Instant::now());
            Err(RunError::from(Ending::Fatal(text.into())))
        });
    assert!(returned.into_inner().unwrap().unwrap() < deadline);
    assert_eq!(result, Err(RunFault::Failed(text.into())));
    assert!(matches!(launch.end, Some(RunFault::Stopped(StopKind::Bound, _))));
}
