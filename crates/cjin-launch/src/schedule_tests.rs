use crate::schedule::schedule;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::TestRun;
use std::collections::BTreeSet;
use std::sync::{atomic::{AtomicBool, Ordering::SeqCst}, Mutex};
use std::time::Duration;

#[test]
fn schedule_stops_launching_and_publishes_the_finished_unit() {
    let cases: Vec<_> = ["first", "second", "third"].into_iter().map(|id| TestCase {
        id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() },
    }).collect();
    let units: Vec<_> = cases.iter().map(|case| vec![case]).collect();
    let stopped = AtomicBool::new(false);
    let launched = Mutex::new(Vec::new());
    let mut published = Vec::new();
    let started = schedule(&units, 1, &BTreeSet::new(), |_| Duration::ZERO, |_| true,
        || stopped.load(SeqCst), |unit| {
            launched.lock().unwrap().push(unit[0].id.clone());
            stopped.store(true, SeqCst);
            Ok(vec![TestRun { input_gap: 0, outcome: "pass".into(), why: String::new(),
                output: String::new(), duration_ms: 1, leftovers: vec![], rows: vec![], group: None }])
        }, |_, _| {}, 0, |index, attempts| {
            published.push((index, attempts.into_iter().map(|a| a.map(|r| r.unwrap().outcome)).collect::<Vec<_>>()));
            true
        });
    assert_eq!(started, 1);
    assert_eq!(*launched.lock().unwrap(), ["first"]);
    assert_eq!(published, [(0, vec![Some("pass".to_string())])]);
}
