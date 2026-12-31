// codechi:test zut
use super::{Duration, Launch, TestCase, TestKind};
use cjin_report::Report;
use cjin_runner::TestRun;
use std::sync::Mutex;
use store_memory::Memory;

fn case(file: &str, i: usize) -> (TestCase, Vec<String>) {
    let node = format!("{file}::test_{i}");
    (TestCase { id: format!("p:{node}"), runner: "p".into(), kind: TestKind::Pytest { node } }, vec![])
}

fn passed(_: &&TestCase) -> TestRun {
    TestRun {
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: 1, rows: vec![], group: None,
        untracked: Vec::new(),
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
        let mut launch = Launch::default();
        if per_case {
            launch.per_case.insert("a.py".into());
        }
        if candidate {
            launch.candidates.insert("a.py".into());
        }
        let mut cases = Vec::new();
        for (file, count) in [("a.py", a), ("b.py", b)] {
            cases.extend((0..count).map(|i| case(file, i)));
        }
        let calls = Mutex::new(Vec::new());
        launch.run(&Memory::default(), "test", &cases, &mut Report::default(), 1, |_| true, |group| {
            calls.lock().unwrap().push(group.len());
            Ok(group.iter().map(passed).collect())
        }).unwrap();
        assert_eq!(calls.into_inner().unwrap(), expected, "a={a}, b={b}, per_case={per_case}, candidate={candidate}");
    }
}

#[test]
fn cheapest_file_moves_up_only_within_its_group() {
    let files = ["f1.py", "f2.py", "r1.py", "r2.py"];
    for (first, expected) in [
        (vec![], ["r2.py", "f1.py", "f2.py", "r1.py"]),
        (vec!["f1.py", "f2.py"], ["f2.py", "f1.py", "r2.py", "r1.py"]),
        (vec!["f1.py"], ["f1.py", "r2.py", "f2.py", "r1.py"]),
    ] {
        let cases: Vec<_> = files.iter().map(|file| case(file, 0)).collect();
        let mut launch = Launch::default();
        for ((case, _), ms) in cases.iter().zip([100_000, 5, 50_000, 1]) {
            launch.durations.insert(case.id.clone(), ms);
        }
        launch.first = cases.iter().filter(|(case, _)| first.contains(&case.file().as_str())).map(|(case, _)| case.id.clone()).collect();
        let calls = Mutex::new(Vec::new());
        launch.run(&Memory::default(), "test", &cases, &mut Report::default(), 1, |_| true, |group| {
            calls.lock().unwrap().push(group[0].file());
            Ok(group.iter().map(passed).collect())
        }).unwrap();
        assert_eq!(calls.into_inner().unwrap(), expected, "first={first:?}");
    }
}

#[test]
fn first_launch_prefers_a_file_that_fits_but_runs_even_when_none_fit() {
    for (second, ms, expected) in [("small.py", 1, "small.py"), ("bigger.py", 200_000, "big.py")] {
        let cases = [case("big.py", 0), case(second, 0)];
        let mut launch = Launch::default();
        launch.durations.insert(cases[0].0.id.clone(), 100_000);
        launch.durations.insert(cases[1].0.id.clone(), ms);
        let calls = Mutex::new(Vec::new());
        let mut report = Report::default();
        let ready = |need| calls.lock().unwrap().is_empty() || need <= Duration::from_secs(10);
        launch.run(&Memory::default(), "test", &cases, &mut report, 1, ready, |group| {
            calls.lock().unwrap().push(group[0].file());
            Ok(group.iter().map(passed).collect())
        }).unwrap();
        assert_eq!(calls.into_inner().unwrap(), [expected], "second={second}");
        assert_eq!(report.ran[0].case.file(), expected, "second={second}");
    }
}
