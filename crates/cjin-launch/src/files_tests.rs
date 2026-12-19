// codechi:test zut
use super::{Launch, TestCase, TestKind};
use cjin_report::Report;
use cjin_runner::TestRun;
use std::sync::Mutex;
use store_memory::Memory;

#[test]
fn file_runs_are_not_split_at_the_argument_limit() {
    for (a, b, per_case, expected) in [
        (250, 0, false, vec![250]),
        (3, 0, true, vec![1, 1, 1]),
        (250, 2, false, vec![250, 2]),
    ] {
        let mut launch = Launch::default();
        if per_case {
            launch.per_case.insert("a.py".into());
        }
        let mut cases = Vec::new();
        for (file, count) in [("a.py", a), ("b.py", b)] {
            for i in 0..count {
                let node = format!("{file}::test_{i}");
                cases.push((TestCase { id: format!("p:{node}"), runner: "p".into(), kind: TestKind::Pytest { node } }, vec![]));
            }
        }
        let calls = Mutex::new(Vec::new());
        launch.run(&Memory::default(), "test", &cases, &mut Report::default(), 1, |_| true, |group| {
            calls.lock().unwrap().push(group.len());
            Ok(group.iter().map(|_| TestRun {
                reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
                leftovers: vec![], duration_ms: 1, rows: vec![], group: None,
            }).collect())
        }).unwrap();
        assert_eq!(calls.into_inner().unwrap(), expected, "a={a}, b={b}, per_case={per_case}");
    }
}
