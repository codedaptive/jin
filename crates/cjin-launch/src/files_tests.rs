// codechi:test zut
use super::{Duration, Launch, TestCase, TestKind};
use cjin_report::Report;
use crate::Ready;
use cjin_runner::{RunFault, StopKind, TestRun};
use std::sync::Mutex;
use store_memory::Memory;

fn case(file: &str, i: usize) -> (TestCase, Vec<String>) {
    let node = format!("{file}::test_{i}");
    (TestCase { id: format!("p:{node}"), runner: "p".into(), kind: TestKind::Pytest { node } }, vec![])
}

fn given(cases: &[(TestCase, Vec<String>)]) -> Launch {
    Launch { files: cases.iter().map(|(case, _)| (case.id.clone(), case.file())).collect(), ..Launch::default() }
}

fn passed(_: &&TestCase) -> TestRun {
    TestRun {
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: 1, rows: vec![], group: None,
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
        launch.run(&Memory::default(), "test", &cases, &mut Report::default(), 1, |_| Ready::Yes, |_| (".".to_string(), None), |group| {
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
        launch.run(&Memory::default(), "test", &cases, &mut Report::default(), 1, |_| Ready::Yes, |_| (".".to_string(), None), |group| {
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
        launch.run(&Memory::default(), "test", &cases, &mut Report::default(), 1, |_| Ready::Yes, |_| (".".to_string(), None), |group| {
            calls.lock().unwrap().push(group[0].file());
            Ok(group.iter().map(passed).collect())
        }).unwrap();
        assert_eq!(calls.into_inner().unwrap(), ["a.py", "b.py", "c.py"], "{files:?}");
    }
}

#[test]
fn first_launch_prefers_a_file_that_fits_but_runs_even_when_none_fit() {
    for (second, ms, expected) in [("small.py", 1, "small.py"), ("bigger.py", 200_000, "big.py")] {
        let cases = [case("big.py", 0), case(second, 0)];
        let mut launch = given(&cases);
        launch.durations.insert(cases[0].0.id.clone(), 100_000);
        launch.durations.insert(cases[1].0.id.clone(), ms);
        let calls = Mutex::new(Vec::new());
        let mut report = Report::default();
        let ready = |need| if need <= Duration::from_secs(10) { Ready::Yes } else { Ready::No };
        let result = launch.run(&Memory::default(), "test", &cases, &mut report, 1, ready, |_| (".".to_string(), None), |group| {
            calls.lock().unwrap().push(group[0].file());
            Ok(group.iter().map(passed).collect())
        });
        assert!(matches!(result, Err(RunFault::Stopped(StopKind::PassedOver, _))));
        assert_eq!(report.remaining, 1);
        assert_eq!(calls.into_inner().unwrap(), [expected], "second={second}");
        assert_eq!(report.ran[0].case.file(), expected, "second={second}");
    }
}
