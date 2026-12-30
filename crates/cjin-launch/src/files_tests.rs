// codechi:test zut
use super::{Launch, TestCase, TestKind};
use cjin_report::Report;
use cjin_runner::{Allowance, Budget, ChecksPassed, Ending, Permit, RunError, RunFault, StopKind, TestRun};
use std::sync::{atomic::{AtomicBool, Ordering}, Mutex};
use std::time::Duration;
use store_memory::Memory;

struct FirstBudget(AtomicBool);
impl Budget for FirstBudget {
    fn fits(&self, need: Duration) -> bool {
        if self.0.load(Ordering::SeqCst) { need <= Duration::from_secs(10) } else { need.is_zero() }
    }
    fn spend(&self) { self.0.store(true, Ordering::SeqCst); }
}

fn case(file: &str, i: usize) -> (TestCase, Vec<String>) {
    let node = format!("{file}::test_{i}");
    (TestCase { id: format!("p:{node}"), runner: "p".into(), kind: TestKind::Pytest { node } }, vec![])
}

fn given(cases: &[(TestCase, Vec<String>)]) -> Launch {
    Launch { files: crate::case_files::case_files(cases), ..Launch::default() }
}

fn passed(_: &&TestCase) -> TestRun {
    TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: std::time::Instant::now(),
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: std::time::Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None,
        untracked: Vec::new(), fault: None,
    }
}

#[test]
fn file_runs_are_not_split_at_the_argument_limit() {
    for (a, b, per_case, candidate, expected) in [
        (250, 0, false, false, vec![250]),
        (3, 0, true, false, vec![1, 1, 1]),
        (3, 0, false, true, vec![3]),
        (250, 2, false, false, vec![250, 2]),
    ] {
        let mut cases = Vec::new();
        for (file, count) in [("a.py", a), ("b.py", b)] {
            cases.extend((0..count).map(|i| case(file, i)));
        }
        let mut launch = given(&cases);
        if per_case {
            launch.per_case.insert("a.py".into());
        }
        if candidate {
            launch.candidates.insert("a.py".into());
        }
        let calls = Mutex::new(Vec::new());
        let permit = Allowance::new(&cjin_runner::Unbounded, &ChecksPassed);
        let db = Memory::default();
        launch.run(&db, &db, "test", &cases, &mut Report::default(), 1, &permit, |_| (".".to_string(), None), |group| {
            permit.start(group)?;
            permit.started();
            calls.lock().unwrap().push(group.len());
            Ok(group.iter().map(passed).collect())
        }).unwrap();
        assert_eq!(calls.into_inner().unwrap(), expected, "a={a}, b={b}, per_case={per_case}, candidate={candidate}");
    }
}

#[test]
fn a_cargo_folder_target_groups_by_the_given_file_of_its_cases() {
    let cargo = |name: &str| (TestCase {
        id: format!("c:pkg/test/dir::{name}"), runner: "c".into(),
        kind: TestKind::Cargo { root: "pkg".into(), kind: "test".into(), target: "dir".into(), name: name.into() },
    }, Vec::new());
    for (label, files, per_case, expected) in [
        ("placed as a whole", vec!["pkg/tests/dir/"; 3], None, vec![3]),
        ("per_case names the folder", vec!["pkg/tests/dir/"; 3], Some("pkg/tests/dir/"), vec![1, 1, 1]),
        ("per_case names the built file", vec!["pkg/tests/dir/"; 3], Some("pkg/tests/dir.rs"), vec![3]),
        ("no file given, per_case names the built file", vec![], Some("pkg/tests/dir.rs"), vec![3]),
        ("placed in two files", vec!["pkg/tests/dir/a.rs", "pkg/tests/dir/a.rs", "pkg/tests/dir/b.rs"], None, vec![2, 1]),
    ] {
        let cases = [cargo("a::one"), cargo("a::two"), cargo("b::one")];
        let mut launch = Launch::default();
        for ((case, _), file) in cases.iter().zip(files) {
            launch.files.insert(case.id.clone(), file.into());
        }
        launch.per_case.extend(per_case.map(String::from));
        let calls = Mutex::new(Vec::new());
        let permit = Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        let db = Memory::default();
        launch.run(&db, &db, "test", &cases, &mut Report::default(), 1, &permit, |_| (".".to_string(), None), |group| {
            permit.start(group)?;
            permit.started();
            calls.lock().unwrap().push(group.len());
            Ok(group.iter().map(passed).collect())
        }).unwrap();
        assert_eq!(calls.into_inner().unwrap(), expected, "{label}");
    }
}

#[test]
fn launch_keeps_the_given_order_whatever_the_stored_durations() {
    for files in [
        [("a.py", 100_000), ("b.py", 1), ("c.py", 50_000)],
        [("a.py", 1), ("b.py", 100_000), ("c.py", 50_000)],
    ] {
        let cases: Vec<_> = files.iter().enumerate().map(|(i, (file, _))| case(file, i)).collect();
        let mut launch = given(&cases);
        for ((case, _), (_, ms)) in cases.iter().zip(&files) {
            launch.durations.insert(case.id.clone(), *ms);
        }
        let calls = Mutex::new(Vec::new());
        let permit = Allowance::new(&cjin_runner::Unbounded, &cjin_runner::ChecksPassed);
        let db = Memory::default();
        launch.run(&db, &db, "test", &cases, &mut Report::default(), 1, &permit, |_| (".".to_string(), None), |group| {
            permit.start(group)?;
            permit.started();
            calls.lock().unwrap().push(group[0].file());
            Ok(group.iter().map(passed).collect())
        }).unwrap();
        assert_eq!(calls.into_inner().unwrap(), ["a.py", "b.py", "c.py"], "{files:?}");
    }
}

#[test]
fn the_first_file_in_to_run_takes_the_first_launch_whatever_it_needs() {
    for (second, ms, expected) in [("small.py", 1, vec!["big.py", "small.py"]), ("bigger.py", 200_000, vec!["big.py"])] {
        let cases = [case("big.py", 0), case(second, 0)];
        let mut launch = given(&cases);
        launch.durations.insert(cases[0].0.id.clone(), 100_000);
        launch.durations.insert(cases[1].0.id.clone(), ms);
        let calls = Mutex::new(Vec::new());
        let mut report = Report::default();
        let budget = FirstBudget(AtomicBool::new(false));
        let permit = Allowance::new(&budget, &ChecksPassed);
        let db = Memory::default();
        let result = launch.run(&db, &db, "test", &cases, &mut report, 1, &permit, |_| (".".to_string(), None), |group| {
            permit.start(group)?;
            permit.started();
            calls.lock().unwrap().push(group[0].file());
            Ok(group.iter().map(passed).collect())
        });
        let left = cases.len() - expected.len();
        assert_eq!(result.is_ok(), left == 0, "second={second}");
        if left > 0 { assert!(matches!(result, Err(RunFault::Stopped(StopKind::PassedOver, _))), "second={second}"); }
        assert_eq!(report.remaining, left, "second={second}");
        assert_eq!(calls.into_inner().unwrap(), expected, "second={second}");
        assert_eq!(report.ran[0].case.file(), "big.py", "second={second}");
        assert_eq!(permit.count(), expected.len(), "second={second}");
        assert_eq!(launch.launched, expected.len(), "second={second}");
    }
}

#[test]
fn a_failed_build_leaves_the_bound_on_launch_only_when_not_returned() {
    let cases = [case("a.py", 0), case("b.py", 0)];
    let permit = Allowance::new(&cjin_runner::Unbounded, &ChecksPassed);
    for files in [&cases[..], &cases[..1], &cases[1..]] {
        let mut launch = given(files);
        launch.roots = [("p:a.py::test_0", "A"), ("p:b.py::test_0", "B")]
            .into_iter().map(|(id, root)| (id.into(), root.into())).collect();
        let db = Memory::default();
        let result = launch.run(&db, &db, "test", files, &mut Report::default(), 1, &permit,
            |_| (".".into(), None), |unit| {
                if unit[0].file() == "a.py" {
                    return Err(RunError::from(Ending::Fatal("1:build failed".into())));
                }
                Err(RunError::from(Ending::NeverStarted { message: "bound".into(), stop: StopKind::Bound }))
            });
        if files[0].0.file() == "a.py" {
            assert_eq!(result, Err(RunFault::Failed("1:build failed".into())));
        } else {
            assert!(matches!(result, Err(RunFault::Stopped(StopKind::Bound, _))));
        }
        if files.len() == 2 {
            assert!(matches!(&launch.end, Some(RunFault::Stopped(StopKind::Bound, _))));
        } else {
            assert!(launch.end.is_none());
        }
    }
}

#[test]
fn a_failed_build_leaves_the_first_launch_to_the_next_file() {
    struct ZeroBudget;
    impl Budget for ZeroBudget {
        fn fits(&self, need: Duration) -> bool { need.is_zero() }
        fn spend(&self) {}
    }
    let cases = [case("a.py", 0), case("a2.py", 0), case("b.py", 0)];
    let mut launch = given(&cases);
    launch.roots = [("p:a.py::test_0", "A"), ("p:a2.py::test_0", "A"), ("p:b.py::test_0", "B")]
        .into_iter().map(|(id, root)| (id.into(), root.into())).collect();
    launch.durations = cases.iter().map(|(case, _)| (case.id.clone(), 50_000)).collect();
    let mut report = Report::default();
    let permit = Allowance::new(&ZeroBudget, &ChecksPassed);
    let calls = Mutex::new(Vec::new());
    let db = Memory::default();
    let result = launch.run(&db, &db, "test", &cases, &mut report, 1, &permit,
        |_| (".".into(), None), |unit| {
            calls.lock().unwrap().push(unit[0].file());
            if unit[0].file() == "a.py" {
                return Err(RunError::from(Ending::Fatal("1:Cargo build failed: A".into())));
            }
            permit.start(unit)?;
            permit.started();
            Ok(unit.iter().map(passed).collect())
        });
    assert_eq!(result, Err(RunFault::Failed("1:Cargo build failed: A".into())));
    assert_eq!(calls.into_inner().unwrap(), ["a.py", "b.py"]);
    assert_eq!(permit.count(), 1);
    assert!(permit.first_granted().is_some());
    assert_eq!(report.ran.iter().map(|run| (run.case.id.as_str(), run.outcome.as_str())).collect::<Vec<_>>(),
        [("p:b.py::test_0", "pass")]);
    assert_eq!(report.pending.iter().map(|(case, _)| case.id.as_str()).collect::<Vec<_>>(),
        ["p:a.py::test_0", "p:a2.py::test_0"]);
    assert!(launch.end.is_none());
}
