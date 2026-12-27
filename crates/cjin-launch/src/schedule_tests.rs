// codechi:test zut
use super::{schedule, Ready, StopMet};
use crate::launch_end::LaunchEnd;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{MetFault, RunError, StopKind, TestRun};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::SeqCst}, Mutex};
use std::time::{Duration, Instant};

#[test]
fn schedule_passes_over_units_that_do_not_fit() {
    let left = Duration::from_secs(10);
    for (seconds, jobs, exclusive_first, expected, ending) in [
        (vec![100, 1], 1, false, vec![1], Some(LaunchEnd::PassedOver)),
        (vec![1, 100, 1], 1, false, vec![0, 2], Some(LaunchEnd::PassedOver)),
        (vec![100, 200], 1, false, vec![0], Some(LaunchEnd::PassedOver)),
        (vec![100, 1], 2, true, vec![1], Some(LaunchEnd::PassedOver)),
        (vec![100, 200], 2, true, vec![0], Some(LaunchEnd::PassedOver)),
        (vec![100, 1, 1], 2, false, vec![1, 2], Some(LaunchEnd::PassedOver)),
        (vec![100], 1, false, vec![0], None),
    ] {
        let cases: Vec<_> = (0..seconds.len()).map(|index| {
            let node = index.to_string();
            TestCase { id: format!("p:{node}"), runner: "p".into(), kind: TestKind::Pytest { node } }
        }).collect();
        let units: Vec<_> = cases.iter().map(|case| vec![case]).collect();
        let needs: BTreeMap<_, _> = cases.iter().enumerate()
            .map(|(i, case)| (&case.id, (i, Duration::from_secs(seconds[i])))).collect();
        let mut exclusive = BTreeSet::new();
        if exclusive_first {
            exclusive.insert(cases[0].id.clone());
        }
        let launched = Mutex::new(Vec::new());
        let mut published = Vec::new();
        let started = schedule(
            &units, jobs, &exclusive,
            |unit| needs[&unit[0].id].1,
            |need| if need <= left { Ready::Yes } else { Ready::No },
            None, || None, || false, &StopMet::default(),
            |unit| {
                launched.lock().unwrap().push(needs[&unit[0].id].0);
                Ok(vec![TestRun {
                    reason: None,
                    input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
                    leftovers: vec![], duration_ms: 1, rows: vec![], group: None,
                    untracked: Vec::new(), fault: None,
                }])
            },
            |_, _| {}, 0,
            |index, _, _| {
                published.push(index);
                true
            },
        );
        let mut launched = launched.into_inner().unwrap();
        if jobs > 1 {
            launched.sort_unstable();
            published.sort_unstable();
        }
        assert_eq!(published, expected, "published for {seconds:?}, jobs={jobs}");
        assert_eq!(launched, expected, "launched for {seconds:?}, jobs={jobs}");
        assert_eq!(started, (expected.len(), ending), "started for {seconds:?}, jobs={jobs}");
    }
}

#[test]
fn schedule_passes_over_a_later_launch_that_no_longer_fits() {
    let pass = || TestRun {
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: 1, rows: vec![], group: None, untracked: vec![], fault: None,
    };
    let rows = [
        ("learn round", Err(RunError::Learned(vec!["x".into()])),
            vec![(0, vec![None, None]), (1, vec![Some("pass".to_string())])]),
        ("later part", Err(RunError::Partial(vec![Some(pass()), None])),
            vec![(0, vec![Some("pass".to_string())]), (0, vec![None]),
                (1, vec![Some("pass".to_string())])]),
    ];
    let mut failed = Vec::new();
    for (label, first, expected) in rows {
        let result = std::panic::catch_unwind(|| {
            let cases = ["a1", "a2", "b"].map(|id| TestCase {
                id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() },
            });
            let units = [vec![&cases[0], &cases[1]], vec![&cases[2]]];
            let limit = AtomicU64::new(10);
            let calls = AtomicUsize::new(0);
            let mut published = Vec::new();
            let started = schedule(&units, 1, &BTreeSet::new(),
                |unit| Duration::from_secs(if unit[0].id.starts_with('a') { 10 } else { 1 }),
                |need| if need.as_secs() <= limit.load(SeqCst) { Ready::Yes } else { Ready::No },
                None, || None, || false, &StopMet::default(),
                |unit| {
                    if calls.fetch_add(1, SeqCst) == 0 {
                        limit.store(3, SeqCst);
                        return first.clone();
                    }
                    Ok(unit.iter().map(|_| pass()).collect())
                },
                |_, _| {}, 1,
                |index, attempts, _| {
                    published.push((index, attempts.into_iter().map(|(_, result)| {
                        result.map(|run| run.unwrap().outcome)
                    }).collect::<Vec<_>>()));
                    true
                });
            assert_eq!(started, (2, Some(LaunchEnd::PassedOver)), "{label}: started");
            assert_eq!(published, expected, "{label}: published");
        });
        if result.is_err() { failed.push(label); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn schedule_publishes_a_kept_run_with_its_late_fault_once() {
    let case = TestCase { id: "a".into(), runner: "p".into(), kind: TestKind::Pytest { node: "a".into() } };
    let met = MetFault::new("swift", "swift test", "wait failed", "tool-failed", Instant::now());
    let pass = TestRun { reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(),
        output: String::new(), duration_ms: 1, leftovers: vec![], rows: vec![], group: None, untracked: vec![], fault: None };
    let mut published = Vec::new();
    schedule(&[vec![&case]], 1, &BTreeSet::new(), |_| Duration::ZERO, |_| Ready::Yes,
        None, || None, || false, &StopMet::default(), |_| Err(RunError::Bounded {
            message: "time".into(), stop: StopKind::Bound, kept: vec![Some(pass.clone())], fault: Some(met.clone()),
        }), |_, _| {}, 0, |index, batch, late| {
            published.push((index, batch, late));
            true
        });
    assert_eq!(published.len(), 1);
    assert_eq!(published[0].0, 0);
    assert!(matches!(published[0].1.as_slice(), [(0, Some(Ok(run)))] if run.outcome == "pass"));
    assert_eq!(published[0].2, Some(met));
}

#[test]
fn schedule_counts_only_processes_that_started() {
    let cases = ["started", "refused"].map(|id| TestCase {
        id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() },
    });
    let units = cases.each_ref().map(|case| vec![case]);
    let mut published = Vec::new();
    let started = schedule(&units, 1, &BTreeSet::new(), |_| Duration::ZERO, |_| Ready::Yes,
        None, || None, || false, &StopMet::default(), |unit| {
            if unit[0].id == "refused" {
                return Err(RunError::NeverStarted { message: "time".into(), stop: StopKind::Bound, fault: None });
            }
            Ok(vec![TestRun { reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(),
                output: String::new(), duration_ms: 1, leftovers: vec![], rows: vec![], group: None, untracked: vec![], fault: None }])
        }, |_, _| {}, 0, |index, attempts, _| {
            published.push((index, attempts));
            true
        });
    assert_eq!(started, (1, None));
    assert_eq!(published.len(), 2);
    assert!(matches!(&published[0].1[0].1, Some(Ok(run)) if run.outcome == "pass"));
    assert!(matches!(&published[1].1[0].1, Some(Err(RunError::NeverStarted { stop: StopKind::Bound, .. }))));
}

#[test]
fn schedule_stops_launching_and_publishes_the_finished_unit() {
    let cases: Vec<_> = ["first", "second", "third"].into_iter().map(|id| TestCase {
        id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() },
    }).collect();
    let units: Vec<_> = cases.iter().map(|case| vec![case]).collect();
    let told = Instant::now();
    let stopped = AtomicBool::new(false);
    let launched = Mutex::new(Vec::new());
    let mut published = Vec::new();
    let started = schedule(&units, 1, &BTreeSet::new(), |_| Duration::ZERO, |_| Ready::Yes,
        None, || stopped.load(SeqCst).then_some(told), || false, &StopMet::default(), |unit| {
            launched.lock().unwrap().push(unit[0].id.clone());
            stopped.store(true, SeqCst);
            Ok(vec![TestRun { reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(),
                output: String::new(), duration_ms: 1, leftovers: vec![], rows: vec![], group: None, untracked: vec![], fault: None }])
        }, |_, _| {}, 0, |index, attempts, _| {
            published.push((index, attempts.into_iter().map(|(_, a)| a.map(|r| r.unwrap().outcome)).collect::<Vec<_>>()));
            true
        });
    assert_eq!(started, (1, Some(LaunchEnd::Stopped(StopKind::Refused))));
    assert_eq!(*launched.lock().unwrap(), ["first"]);
    assert_eq!(published, [(0, vec![Some("pass".to_string())])]);
}

#[test]
fn schedule_names_the_stop_that_kept_a_unit_from_launching() {
    let case = TestCase { id: "a".into(), runner: "p".into(), kind: TestKind::Pytest { node: "a".into() } };
    let units = [vec![&case]];
    let base = Instant::now();
    let hour = |count: u64| base + Duration::from_secs(3600 * count);
    let mut failed = Vec::new();
    for (label, deadline, told, told_by_ready, answer, expected) in [
        ("bound passed before a later told stop", Some(base), Some(hour(1)), false, Ready::Yes, (0, Some(LaunchEnd::Stopped(StopKind::Bound)))),
        ("told stop before the bound", Some(hour(1)), Some(base), false, Ready::Yes, (0, Some(LaunchEnd::Stopped(StopKind::Refused)))),
        ("told before the bound while ready answers no", Some(hour(1)), Some(base), true, Ready::No, (0, Some(LaunchEnd::Stopped(StopKind::Refused)))),
        ("told before the bound while ready answers yes", Some(hour(1)), Some(base), true, Ready::Yes, (0, Some(LaunchEnd::Stopped(StopKind::Refused)))),
        ("told after the bound while ready answers no", Some(hour(1)), Some(hour(2)), true, Ready::No, (0, Some(LaunchEnd::Stopped(StopKind::Bound)))),
        ("bound passed, no stop", Some(base), None, false, Ready::Yes, (0, Some(LaunchEnd::Stopped(StopKind::Bound)))),
        ("ready no, no stop", None, None, false, Ready::No, (1, None)),
    ] {
        let stopped = AtomicBool::new(!told_by_ready);
        let started = schedule(&units, 1, &BTreeSet::new(), |_| Duration::ZERO,
            |_| {
                stopped.store(true, SeqCst);
                answer
            },
            deadline, || told.filter(|_| stopped.load(SeqCst)), || false, &StopMet::default(),
            |_| Err(RunError::Fatal("launched".into())), |_, _| {}, 0, |_, _, _| true);
        if started != expected { failed.push((label, started)); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn schedule_launches_no_picked_unit_after_the_gate_shut() {
    let cases = ["a", "b"].map(|id| TestCase {
        id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() },
    });
    let units = cases.each_ref().map(|case| vec![case]);
    let b_entered = AtomicBool::new(false);
    let shut = AtomicBool::new(false);
    let wait_for = |flag: &AtomicBool| {
        let deadline = Instant::now() + Duration::from_secs(10);
        while !flag.load(SeqCst) {
            assert!(Instant::now() < deadline, "parallel test synchronization timed out");
            std::thread::yield_now();
        }
    };
    let launched = Mutex::new(Vec::new());
    let mut published = Vec::new();
    let started = schedule(&units, 2, &BTreeSet::new(),
        |unit| Duration::from_millis(if unit[0].id == "a" { 1 } else { 2 }),
        |need| {
            if need == Duration::from_millis(2) && !b_entered.swap(true, SeqCst) {
                wait_for(&shut);
            }
            Ready::Yes
        },
        None, || None, || shut.load(SeqCst), &StopMet::default(),
        |unit| {
            launched.lock().unwrap().push(unit[0].id.clone());
            if unit[0].id == "a" {
                wait_for(&b_entered);
                shut.store(true, SeqCst);
            }
            Ok(vec![TestRun { reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(),
                output: String::new(), duration_ms: 1, leftovers: vec![], rows: vec![], group: None, untracked: vec![], fault: None }])
        }, |_, _| {}, 0, |index, attempts, _| {
            published.push((index, attempts.into_iter().map(|(_, a)| a.map(|r| r.unwrap().outcome)).collect::<Vec<_>>()));
            true
        });
    assert_eq!(started, (1, None));
    assert_eq!(*launched.lock().unwrap(), ["a"]);
    published.sort_unstable_by_key(|(index, _)| *index);
    assert_eq!(published, [(0, vec![Some("pass".to_string())]), (1, vec![None])]);
}
