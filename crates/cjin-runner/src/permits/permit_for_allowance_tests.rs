// codechi:test zut
use crate::{Allowance, Budget, ChecksPassed, Ending, Guard, Permit, RunError, StopKind};
use cjin_cases::{TestCase, TestKind};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Barrier;
use std::time::{Duration, Instant};

struct Flag(AtomicBool);

impl Guard for Flag {
    fn passed(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

struct FixedBudget {
    spent: AtomicBool,
    left: Duration,
}

impl Budget for FixedBudget {
    fn fits(&self, need: Duration) -> bool {
        !self.spent.load(Ordering::SeqCst) || need <= self.left
    }

    fn spend(&self) {
        self.spent.store(true, Ordering::SeqCst);
    }
}

struct Clock {
    left: Duration,
    passed: bool,
    spent: AtomicUsize,
}

impl Budget for Clock {
    fn fits(&self, need: Duration) -> bool {
        !self.passed && need <= self.left
    }

    fn spend(&self) {
        self.spent.fetch_add(1, Ordering::SeqCst);
    }
}

fn case(id: &str) -> TestCase {
    TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() } }
}

#[test]
fn first_granted_tracks_only_the_first_yes() {
    for (label, guard_passed, clock_passed) in [
        ("nothing", true, false),
        ("looks", true, false),
        ("guard", false, false),
        ("shut", true, false),
        ("time does not fit", true, false),
        ("time has passed", true, true),
        ("first yes", true, false),
    ] {
        let clock = Clock { left: Duration::from_millis(100), passed: clock_passed, spent: AtomicUsize::new(0) };
        let guard = Flag(AtomicBool::new(guard_passed));
        let permit = Allowance::new(&clock, &guard);
        let small = case("small");
        let big = case("big");
        permit.open(&BTreeMap::from([("small".into(), 50), ("big".into(), 200)]), &BTreeMap::new(), &BTreeMap::new());
        assert_eq!(permit.first_granted(), None, "{label}");
        match label {
            "nothing" => {}
            "looks" => {
                assert!(permit.fits(&[&small]), "{label}");
                assert!(permit.fits(&[&small]), "{label}");
            }
            "guard" | "time has passed" => assert!(permit.start(&[&small]).is_err(), "{label}"),
            "shut" => {
                permit.shut(Instant::now());
                assert!(permit.start(&[&small]).is_err(), "{label}");
            }
            "time does not fit" => assert!(permit.start(&[&big]).is_err(), "{label}"),
            "first yes" => {
                let before = Instant::now();
                assert!(permit.start(&[&small]).is_ok(), "{label}");
                let after = Instant::now();
                let first = permit.first_granted().expect("the first yes has a moment");
                assert!((before..=after).contains(&first), "{label}");
                assert!(permit.start(&[&small]).is_ok(), "{label}");
                assert_eq!(permit.first_granted(), Some(first), "{label}");
                assert!(permit.fits(&[&small]), "{label}");
                assert_eq!(permit.first_granted(), Some(first), "{label}");
                assert!(permit.start(&[&big]).is_err(), "{label}");
                assert_eq!(permit.first_granted(), Some(first), "{label}");
                guard.0.store(false, Ordering::SeqCst);
                assert!(permit.start(&[&small]).is_err(), "{label}");
                assert_eq!(permit.first_granted(), Some(first), "{label}");
                guard.0.store(true, Ordering::SeqCst);
                permit.shut(Instant::now());
                assert!(permit.start(&[&small]).is_err(), "{label}");
                assert_eq!(permit.first_granted(), Some(first), "{label}");
                continue;
            }
            _ => unreachable!(),
        }
        assert_eq!(permit.first_granted(), None, "{label}");
    }
}

#[test]
fn shut_at_returns_the_first_shut_moment() {
    let permit = Allowance::new(&crate::Unbounded, &ChecksPassed);
    let first = Instant::now();
    assert_eq!(permit.shut_at(), None);
    permit.shut(first);
    permit.shut(first + Duration::from_secs(1));
    assert_eq!(permit.shut_at(), Some(first));
}

#[test]
fn parallel_starts_commit_the_first_allowance_only_once() {
    let budget = FixedBudget { spent: AtomicBool::new(false), left: Duration::from_millis(100) };
    let permit = Allowance::new(&budget, &ChecksPassed);
    let cases = [case("a"), case("b")];
    permit.open(&BTreeMap::from([("a".into(), 200), ("b".into(), 200)]), &BTreeMap::new(), &BTreeMap::new());
    let barrier = Barrier::new(2);
    let before = Instant::now();
    let results = std::thread::scope(|scope| {
        let handles: Vec<_> = cases.iter().map(|case| {
            let permit = &permit;
            let barrier = &barrier;
            scope.spawn(move || {
                barrier.wait();
                let result = permit.start(&[case]);
                (result, permit.first_granted())
            })
        }).collect();
        handles.into_iter().map(|handle| handle.join().unwrap()).collect::<Vec<_>>()
    });
    let after = Instant::now();
    assert_eq!(results.iter().filter(|(result, _)| result.is_ok()).count(), 1);
    assert_eq!(results.iter().filter(|(result, _)| matches!(result,
        Err(RunError { ending: Ending::NeverStarted { stop: StopKind::PassedOver, .. }, faults, .. }) if faults.is_empty()
    )).count(), 1);
    let first = permit.first_granted().expect("the granted ask has a moment");
    assert!((before..=after).contains(&first));
    assert!(results.iter().all(|(_, moment)| *moment == Some(first)));
    assert_eq!(permit.count(), 0);
}

#[test]
fn start_and_fits_follow_open_shut_and_stored_duration_totals() {
    let cases = [case("a"), case("b"), case("missing")];
    for (durations, selected, expected) in [
        (vec![("a", 40), ("b", 60)], vec![0, 1], true),
        (vec![("a", 40), ("b", 61)], vec![0, 1], false),
        (vec![("a", 100)], vec![0, 2], true),
        (vec![("a", -100), ("b", 101)], vec![0, 1], true),
    ] {
        let budget = FixedBudget { spent: AtomicBool::new(false), left: Duration::from_millis(100) };
        let permit = Allowance::new(&budget, &ChecksPassed);
        assert!(permit.fits(&[&cases[0]]));
        assert!(permit.start(&[&cases[0]]).is_ok());
        assert_eq!(permit.count(), 0);
        let durations = durations.into_iter().map(|(id, ms)| (id.into(), ms)).collect();
        permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
        let selected: Vec<_> = selected.into_iter().map(|i| &cases[i]).collect();
        assert_eq!(permit.fits(&selected), expected, "{durations:?} {selected:?}");
        let result = permit.start(&selected);
        assert_eq!(result.is_ok(), expected, "{durations:?} {selected:?}");
        if let Err(error) = result {
            assert_eq!(error, RunError::from(Ending::NeverStarted {
                message: cjin_cases::PASSED_OVER.into(), stop: StopKind::PassedOver,
            }));
        }
        assert_eq!(permit.count(), 0);
        permit.started();
        assert_eq!(permit.count(), 1);
        let shut = Instant::now();
        permit.shut(shut);
        let stopped = RunError::from(Ending::NotStarted {
            message: "a was not started: this call stopped launching; it runs on the next call.".into(),
        });
        assert!(!permit.fits(&[&cases[0]]));
        assert_eq!(permit.start(&[&cases[0]]).unwrap_err(), stopped);
        permit.open(&BTreeMap::new(), &BTreeMap::new(), &BTreeMap::new());
        assert_eq!(permit.shut_at(), Some(shut));
        assert!(!permit.fits(&[&cases[0]]));
        assert_eq!(permit.start(&[&cases[0]]).unwrap_err(), stopped);
        assert_eq!(permit.count(), 1);
    }
}

#[test]
fn halt_stops_launching_until_open_and_names_no_store_moment() {
    let permit = Allowance::new(&crate::Unbounded, &ChecksPassed);
    let a = case("a");
    permit.open(&BTreeMap::new(), &BTreeMap::new(), &BTreeMap::new());
    permit.halt();
    assert_eq!(permit.shut_at(), None);
    assert!(!permit.fits(&[&a]));
    assert_eq!(permit.start(&[&a]), Err(RunError::from(Ending::NotStarted {
        message: "a was not started: this call stopped launching; it runs on the next call.".into(),
    })));
    permit.open(&BTreeMap::new(), &BTreeMap::new(), &BTreeMap::new());
    assert!(permit.fits(&[&a]));
    assert_eq!(permit.start(&[&a]), Ok(()));
}

#[test]
fn first_launch_yes_is_independent_of_process_count() {
    let big = case("big");
    let small = case("small");
    for started_first in [false, true] {
        let clock = Clock { left: Duration::from_millis(100), passed: false, spent: AtomicUsize::new(0) };
        let permit = Allowance::new(&clock, &ChecksPassed);
        permit.open(&BTreeMap::from([("big".into(), 200), ("small".into(), 100)]), &BTreeMap::new(), &BTreeMap::new());
        permit.head(&[&big]);
        if started_first {
            permit.started();
        }
        assert!(permit.start(&[&big]).is_ok(), "started_first={started_first}");
        assert_eq!(permit.count(), usize::from(started_first));
        assert_eq!(permit.start(&[&big]), Err(RunError::from(Ending::NeverStarted { message: cjin_cases::PASSED_OVER.into(), stop: StopKind::PassedOver })));
        assert!(permit.start(&[&small]).is_ok());
        assert_eq!(clock.spent.load(Ordering::SeqCst), 2);
    }
}

#[test]
fn first_launch_yes_stays_spent_without_a_started_process_and_looks_spend_nothing() {
    let clock = Clock { left: Duration::from_millis(100), passed: false, spent: AtomicUsize::new(0) };
    let big = case("big");
    let durations = BTreeMap::from([("big".into(), 200)]);
    let permit = Allowance::new(&clock, &ChecksPassed);
    permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
    permit.head(&[&big]);
    assert!(permit.start(&[&big]).is_ok());
    assert_eq!(permit.count(), 0);
    assert_eq!(permit.start(&[&big]), Err(RunError::from(Ending::NeverStarted { message: cjin_cases::PASSED_OVER.into(), stop: StopKind::PassedOver })));
    assert_eq!(clock.spent.load(Ordering::SeqCst), 1);

    let fresh_clock = Clock { left: Duration::from_millis(100), passed: false, spent: AtomicUsize::new(0) };
    let fresh = Allowance::new(&fresh_clock, &ChecksPassed);
    fresh.open(&durations, &BTreeMap::new(), &BTreeMap::new());
    fresh.head(&[&big]);
    assert!(fresh.fits(&[&big]));
    assert!(fresh.fits(&[&big]));
    assert_eq!(fresh_clock.spent.load(Ordering::SeqCst), 0);
    assert!(fresh.start(&[&big]).is_ok());
    assert_eq!(fresh_clock.spent.load(Ordering::SeqCst), 1);
}

#[test]
fn first_launch_yes_requires_time_remaining_and_launching() {
    let big = case("big");
    let zero = case("zero");
    for (passed, shut, selected, expected) in [
        (false, false, &big, None),
        (true, false, &zero, Some(RunError::from(Ending::NeverStarted { message: cjin_cases::PASSED_OVER.into(), stop: StopKind::PassedOver }))),
        (false, true, &big, Some(RunError::from(Ending::NotStarted { message: "big was not started: this call stopped launching; it runs on the next call.".into() }))),
    ] {
        let clock = Clock { left: Duration::from_millis(100), passed, spent: AtomicUsize::new(0) };
        let permit = Allowance::new(&clock, &ChecksPassed);
        permit.open(&BTreeMap::from([("big".into(), 200), ("zero".into(), 0)]), &BTreeMap::new(), &BTreeMap::new());
        permit.head(&[selected]);
        if shut {
            permit.shut(Instant::now());
        }
        let result = permit.start(&[selected]);
        match &expected {
            None => assert_eq!(result, Ok(()), "passed={passed} shut={shut}"),
            Some(error) => assert_eq!(result, Err(error.clone()), "passed={passed} shut={shut}"),
        }
        assert_eq!(clock.spent.load(Ordering::SeqCst), usize::from(expected.is_none()));
    }
}

#[test]
fn first_launch_looks_do_not_reserve_the_yes() {
    let clock = Clock { left: Duration::from_millis(100), passed: false, spent: AtomicUsize::new(0) };
    let permit = Allowance::new(&clock, &ChecksPassed);
    let first = case("first");
    let second = case("second");
    permit.open(&BTreeMap::from([("first".into(), 200), ("second".into(), 200)]), &BTreeMap::new(), &BTreeMap::new());
    permit.head(&[&first, &second]);

    assert!(permit.fits(&[&first]));
    assert!(permit.fits(&[&second]));
    assert_eq!(clock.spent.load(Ordering::SeqCst), 0);
    assert!(permit.start(&[&first]).is_ok());
    assert_eq!(permit.start(&[&second]), Err(RunError::from(Ending::NeverStarted { message: cjin_cases::PASSED_OVER.into(), stop: StopKind::PassedOver })));
    assert_eq!(clock.spent.load(Ordering::SeqCst), 1);
}

#[test]
fn first_launch_runs_when_every_stored_duration_exceeds_the_bound_and_records_the_denial() {
    struct Bound {
        within: Duration,
        denied: std::sync::Mutex<Option<Duration>>,
    }
    impl Budget for Bound {
        fn fits(&self, need: Duration) -> bool {
            let ok = need <= self.within;
            if !ok {
                self.denied.lock().unwrap().get_or_insert(need);
            }
            ok
        }
        fn spend(&self) {}
    }
    let bound = Bound { within: Duration::from_secs(20), denied: std::sync::Mutex::new(None) };
    let permit = Allowance::new(&bound, &ChecksPassed);
    let first = case("first");
    let second = case("second");
    permit.open(&BTreeMap::from([("first".into(), 23_000), ("second".into(), 23_000)]), &BTreeMap::new(), &BTreeMap::new());
    permit.head(&[&first]);
    let mut launched = 0;
    for case in [&first, &second] {
        let fits = permit.fits(&[case]);
        if case.id == "first" {
            assert_eq!(*bound.denied.lock().unwrap(), Some(Duration::from_secs(23)));
        }
        if fits && permit.start(&[case]).is_ok() {
            permit.started();
            launched += 1;
        }
    }
    assert_eq!(launched, 1);
    assert_eq!(permit.count(), 1);
    assert_eq!(*bound.denied.lock().unwrap(), Some(Duration::from_secs(23)));
}

#[test]
fn no_look_or_ask_is_allowed_until_the_guard_has_passed() {
    struct Counted {
        left: Duration,
        asked: AtomicUsize,
        spent: AtomicUsize,
    }
    impl Budget for Counted {
        fn fits(&self, need: Duration) -> bool {
            self.asked.fetch_add(1, Ordering::SeqCst);
            need <= self.left
        }
        fn spend(&self) {
            self.spent.fetch_add(1, Ordering::SeqCst);
        }
    }
    let guard = Flag(AtomicBool::new(false));
    let budget = Counted { left: Duration::from_millis(100), asked: AtomicUsize::new(0), spent: AtomicUsize::new(0) };
    let permit = Allowance::new(&budget, &guard);
    let fit = case("fit");
    let over = case("over");
    permit.open(&BTreeMap::from([("fit".into(), 50), ("over".into(), 200)]), &BTreeMap::new(), &BTreeMap::new());
    permit.head(&[&over]);

    assert!(!permit.checks_passed());
    assert!(!permit.fits(&[&fit]));
    assert_eq!(permit.start(&[&fit]), Err(RunError::from(Ending::NotStarted {
        message: "fit was not started: the store and Ting checks have not passed; it runs on the next call.".into(),
    })));
    assert_eq!(budget.asked.load(Ordering::SeqCst), 0);
    assert_eq!(budget.spent.load(Ordering::SeqCst), 0);

    guard.0.store(true, Ordering::SeqCst);
    assert!(permit.checks_passed());
    assert!(permit.fits(&[&over]));
    assert_eq!(permit.start(&[&over]), Ok(()));
    assert_eq!(budget.spent.load(Ordering::SeqCst), 1);
}

#[test]
fn only_the_head_takes_the_first_launch_and_open_clears_it() {
    let cases = [case("a"), case("b"), case("c")];
    let durations = BTreeMap::from([("a".into(), 200), ("b".into(), 200), ("c".into(), 200)]);
    for (head, reopened, asked, expected) in [
        (vec![0], false, vec![1], false),
        (vec![0], false, vec![0], true),
        (vec![0, 1], false, vec![1], true),
        (vec![0, 1], false, vec![0, 1], true),
        (vec![0], false, vec![0, 1], false),
        (vec![0], true, vec![0], false),
    ] {
        let clock = Clock { left: Duration::from_millis(100), passed: false, spent: AtomicUsize::new(0) };
        let permit = Allowance::new(&clock, &ChecksPassed);
        permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
        permit.head(&head.iter().map(|&i| &cases[i]).collect::<Vec<_>>());
        if reopened {
            permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
        }
        let asked: Vec<_> = asked.into_iter().map(|i| &cases[i]).collect();
        let label = format!("head={head:?} reopened={reopened} asked={asked:?}");
        assert_eq!(permit.fits(&asked), expected, "{label}");
        assert_eq!(permit.start(&asked), if expected { Ok(()) } else { Err(RunError::from(Ending::NeverStarted { message: cjin_cases::PASSED_OVER.into(), stop: StopKind::PassedOver })) }, "{label}");
        assert_eq!(clock.spent.load(Ordering::SeqCst), usize::from(expected), "{label}");
    }
}
