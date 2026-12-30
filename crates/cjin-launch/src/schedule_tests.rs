// codechi:test zut
use super::{schedule, StopMet};
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{Allowance, Budget, ChecksPassed, Ending, MetFault, Permit, RunError, StopKind, TestRun, Unbounded};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering::SeqCst}, mpsc, Barrier, Mutex};
use std::time::{Duration, Instant};

struct ScriptedBudget {
    left: Duration,
    spent: AtomicUsize,
    first_free: bool,
}

impl Budget for ScriptedBudget {
    fn fits(&self, need: Duration) -> bool {
        (self.first_free && self.spent.load(SeqCst) == 0) || need <= self.left
    }
    fn spend(&self) { self.spent.fetch_add(1, SeqCst); }
}

fn case(id: &str) -> TestCase {
    TestCase { id: id.into(), runner: "p".into(), kind: TestKind::Pytest { node: id.into() } }
}

fn pass() -> TestRun {
    TestRun {
        started: std::time::UNIX_EPOCH, started_monotonic: Instant::now(),
        ended_at: std::time::UNIX_EPOCH, ended_monotonic: Instant::now(), evidence: Default::default(), build_records: Default::default(),
        reason: None, input_gap: 0, outcome: "pass".into(), why: String::new(), output: String::new(),
        leftovers: vec![], duration_ms: Some(1), file_duration_ms: None, rows: vec![], group: None, untracked: vec![], fault: None }
}

#[test]
fn schedule_passes_over_units_that_do_not_fit() {
    let over = Some(StopKind::PassedOver);
    for (seconds, jobs, exclusive_first, first_used, expected, ending) in [
        (vec![100, 1], 1, false, true, vec![1], over),
        (vec![1, 100, 1], 1, false, true, vec![0, 2], over),
        (vec![100, 200], 1, false, true, vec![], over),
        (vec![100, 200], 1, false, false, vec![0], over),
        (vec![200, 100, 100], 1, false, false, vec![0], over),
        (vec![100, 1], 2, true, true, vec![1], over),
        (vec![100, 200], 2, true, false, vec![0], over),
        (vec![100, 1, 1], 2, false, true, vec![1, 2], over),
        (vec![100], 1, false, false, vec![0], None),
    ] {
        let cases: Vec<_> = (0..seconds.len()).map(|i| case(&format!("p:{i}"))).collect();
        let units: Vec<_> = cases.iter().map(|case| vec![case]).collect();
        let durations: BTreeMap<_, _> = cases.iter().zip(&seconds).map(|(case, seconds)| (case.id.clone(), seconds * 1000)).collect();
        let budget = ScriptedBudget { left: Duration::from_secs(10), spent: AtomicUsize::new(0), first_free: false };
        let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
        permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
        if first_used { assert!(permit.start(&[]).is_ok()); }
        let mut exclusive = BTreeSet::new();
        if exclusive_first { exclusive.insert(cases[0].id.clone()); }
        let launched = Mutex::new(Vec::new());
        let mut published = Vec::new();
        let stop = schedule(|_| false, &units, jobs, &exclusive, &permit,
            None, || None, &StopMet::default(), |unit| {
            permit.start(unit)?;
            permit.started();
            launched.lock().unwrap().push(unit[0].id.clone());
            Ok(vec![pass()])
        }, |_, _| {}, 0, |index, attempts, _| {
            published.push((index, attempts.into_iter().map(|(_, result)| result.map(|run| run.unwrap().outcome)).collect::<Vec<_>>()));
            true
        });
        assert_eq!(stop, ending, "seconds={seconds:?} jobs={jobs}");
        let mut launched = launched.into_inner().unwrap();
        launched.sort();
        published.sort_unstable();
        let expected_ids: Vec<_> = expected.iter().map(|i| format!("p:{i}")).collect();
        let expected_published: Vec<_> = (0..seconds.len()).map(|i| (i, vec![expected.contains(&i).then(|| "pass".to_string())])).collect();
        assert_eq!(launched, expected_ids, "seconds={seconds:?} jobs={jobs} first_used={first_used}");
        assert_eq!(published, expected_published, "seconds={seconds:?} jobs={jobs} first_used={first_used}");
        assert_eq!(budget.spent.load(SeqCst), expected.len() + usize::from(first_used));
        assert_eq!(permit.count(), expected.len());
    }
}

#[test]
fn schedule_passes_over_a_later_launch_that_no_longer_fits() {
    struct ShrinkingBudget { left: AtomicU64, spent: AtomicUsize }
    impl Budget for ShrinkingBudget {
        fn fits(&self, need: Duration) -> bool { need.as_secs() <= self.left.load(SeqCst) }
        fn spend(&self) { self.spent.fetch_add(1, SeqCst); }
    }
    for (label, first, expected) in [
        ("learned", Err(RunError::from(Ending::Learned(vec!["tool".into()]))),
            vec![(0, vec![None, None]), (1, vec![Some("pass".to_string())])]),
        ("part", Err(RunError::from(Ending::Partial).with_kept(vec![Some(pass()), None])),
            vec![(0, vec![Some("pass".to_string())]), (0, vec![None]), (1, vec![Some("pass".to_string())])]),
    ] {
        let cases = [case("a1"), case("a2"), case("b")];
        let units = [vec![&cases[0], &cases[1]], vec![&cases[2]]];
        let budget = ShrinkingBudget { left: AtomicU64::new(10), spent: AtomicUsize::new(0) };
        let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
        let durations = BTreeMap::from([("a1".into(), 5_000), ("a2".into(), 5_000), ("b".into(), 1_000)]);
        permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
        let calls = AtomicUsize::new(0);
        let mut published = Vec::new();
        let stop = schedule(|_| false, &units, 1, &BTreeSet::new(), &permit,
            None, || None, &StopMet::default(), |unit| {
            permit.start(unit)?;
            permit.started();
            if calls.fetch_add(1, SeqCst) == 0 {
                budget.left.store(3, SeqCst);
                return first.clone();
            }
            Ok(unit.iter().map(|_| pass()).collect())
        }, |_, _| {}, 1, |index, attempts, _| {
            published.push((index, attempts.into_iter().map(|(_, result)| result.map(|run| run.unwrap().outcome)).collect::<Vec<_>>()));
            true
        });
        assert_eq!(stop, Some(StopKind::PassedOver), "{label}");
        assert_eq!(permit.count(), 2, "{label}");
        assert_eq!(budget.spent.load(SeqCst), 2, "{label}");
        assert_eq!(published, expected, "{label}");
    }
}

#[test]
fn schedule_failed_build_does_not_spend_the_first_launch() {
    for failed_builds in [1, 2] {
        let cases: Vec<_> = (0..=failed_builds).map(|i| case(&format!("p:{i}"))).collect();
        let units: Vec<_> = cases.iter().map(|case| vec![case]).collect();
        let budget = ScriptedBudget { left: Duration::ZERO, spent: AtomicUsize::new(0), first_free: true };
        let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
        let durations = cases.iter().map(|case| (case.id.clone(), 1000)).collect();
        permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
        let mut published = Vec::new();
        let stop = schedule(|_| false, &units, 1, &BTreeSet::new(), &permit,
            None, || None, &StopMet::default(), |unit| {
            if unit[0].id != format!("p:{failed_builds}") {
                return Err(RunError::from(Ending::Pending { message: "build failed".into(), fault: Some("build failed".into()),
                    tracer_fault: false, unkept: None, retry_on_change: None, reads: vec![] }));
            }
            permit.start(unit)?;
            permit.started();
            Ok(vec![pass()])
        }, |_, _| {}, 0, |index, attempts, _| { published.push((index, attempts)); true });
        assert_eq!(budget.spent.load(SeqCst), 1);
        assert_eq!(permit.count(), 1);
        assert_eq!(stop, None, "failed_builds={failed_builds}");
        for (index, attempts) in &published {
            if *index < failed_builds {
                assert!(matches!(&attempts[0].1, Some(Err(RunError { ending: Ending::Pending { fault: Some(_), .. }, .. }))));
            } else {
                assert!(matches!(&attempts[0].1, Some(Ok(_))));
            }
        }
        assert_eq!(published.len(), failed_builds + 1);
    }
}

#[test]
fn schedule_counts_each_learned_part_retry_and_parallel_process() {
    for (label, jobs, mode, expected) in [("learned", 2, 0, 2), ("part", 2, 1, 2),
        ("retry", 2, 2, 3), ("parallel", 2, 3, 2)] {
        let cases = [case("a"), case("b")];
        let units = if mode == 3 { vec![vec![&cases[0]], vec![&cases[1]]] }
            else { vec![vec![&cases[0], &cases[1]]] };
        let budget = ScriptedBudget { left: Duration::MAX, spent: AtomicUsize::new(0), first_free: false };
        let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
        let runs = AtomicUsize::new(0);
        let mut published = Vec::new();
        schedule(|_| false, &units, jobs, &BTreeSet::new(), &permit,
            None, || None, &StopMet::default(), |unit| {
            permit.start(unit)?;
            permit.started();
            let at = runs.fetch_add(1, SeqCst);
            if at == 0 {
                match mode {
                    0 => return Err(RunError::from(Ending::Learned(vec!["tool".into()]))),
                    1 => return Err(RunError::from(Ending::Partial).with_kept(vec![Some(pass()), None])),
                    2 => return Err(RunError::unknown("a")),
                    _ => {}
                }
            }
            Ok(unit.iter().map(|_| pass()).collect())
        }, |_, _| {}, 1, |index, attempts, _| { published.push((index, attempts)); true });
        assert_eq!(runs.load(SeqCst), expected, "{label}");
        assert_eq!(budget.spent.load(SeqCst), expected, "{label}");
        assert_eq!(permit.count(), expected, "{label}");
        assert_eq!(published.iter().map(|(_, batch)| batch.len()).sum::<usize>(), 2, "{label}");
    }
}

#[test]
fn schedule_moves_the_first_launch_past_a_guard_refusal() {
    struct Checks(AtomicBool);
    impl cjin_runner::Guard for Checks {
        fn passed(&self) -> bool { self.0.swap(true, SeqCst) }
    }
    let cases = [case("a"), case("b")];
    let units = cases.each_ref().map(|case| vec![case]);
    let budget = ScriptedBudget { left: Duration::ZERO, spent: AtomicUsize::new(0), first_free: false };
    let checks = Checks(AtomicBool::new(false));
    let permit = Allowance::new(&budget, &checks);
    let durations = BTreeMap::from([("a".into(), 1_000), ("b".into(), 2_000)]);
    permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
    let launched = Mutex::new(Vec::new());
    let mut pending = [true, true];
    let stop = schedule(|_| false, &units, 2, &BTreeSet::from(["a".into()]), &permit,
        None, || None, &StopMet::default(), |unit| {
        permit.start(unit)?;
        permit.started();
        launched.lock().unwrap().push(unit[0].id.clone());
        Ok(vec![pass()])
    }, |_, _| {}, 0, |index, attempts, _| {
        pending[index] &= attempts.iter().all(|(_, result)| result.is_none());
        true
    });
    assert_eq!(launched.into_inner().unwrap(), ["b"]);
    assert_eq!(budget.spent.load(SeqCst), 1);
    assert_eq!(permit.count(), 1);
    assert_eq!(pending, [true, false]);
    assert_eq!(stop, None);
}

#[test]
fn schedule_gate_and_decline_leave_work_pending_without_a_start() {
    struct GateBudget { fits: AtomicUsize, spent: AtomicUsize }
    impl Budget for GateBudget {
        fn fits(&self, _: Duration) -> bool { self.fits.fetch_add(1, SeqCst); true }
        fn spend(&self) { self.spent.fetch_add(1, SeqCst); }
    }
    struct Checks(AtomicBool);
    impl cjin_runner::Guard for Checks {
        fn passed(&self) -> bool { self.0.load(SeqCst) }
    }
    let cases = [case("a"), case("b")];
    let units = cases.each_ref().map(|case| vec![case]);
    for (deadline, expected) in [(None, None), (Some(Instant::now()), Some(StopKind::Bound))] {
        let budget = GateBudget { fits: AtomicUsize::new(0), spent: AtomicUsize::new(0) };
        let checks = Checks(AtomicBool::new(false));
        let permit = Allowance::new(&budget, &checks);
        let mut pending = [true, true];
        let stop = schedule(|_| false, &units, 2, &BTreeSet::new(), &permit,
            deadline, || None, &StopMet::default(), |_| panic!("guard blocked the run"),
            |_, _| {}, 0, |index, attempts, _| {
                pending[index] &= attempts.iter().all(|(_, result)| result.is_none());
                true
            });
        assert_eq!(stop, expected);
        assert_eq!(pending, [true, true]);
        assert_eq!(permit.count(), 0);
        assert_eq!(budget.fits.load(SeqCst), 0);
        assert_eq!(budget.spent.load(SeqCst), 0);
        if deadline.is_none() {
            checks.0.store(true, SeqCst);
            assert!(permit.fits(&units[0]));
            assert_eq!(permit.start(&units[0]), Ok(()));
            assert_eq!(budget.spent.load(SeqCst), 1);
        }
    }

    for gate_shut in [true, false] {
        let cases = [case("a")];
        let units = [vec![&cases[0]]];
        let budget = GateBudget { fits: AtomicUsize::new(0), spent: AtomicUsize::new(0) };
        let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
        let entered = AtomicUsize::new(0);
        let mut published = Vec::new();
        if gate_shut { permit.shut(Instant::now()); }
        schedule(|_| false, &units, 1, &BTreeSet::new(), &permit,
            None, || None, &StopMet::default(), |unit| {
            entered.fetch_add(1, SeqCst);
            permit.shut(Instant::now());
            permit.start(unit)?;
            permit.started();
            Ok(vec![pass()])
        }, |_, _| {}, 0, |index, attempts, _| { published.push((index, attempts)); true });
        assert_eq!(entered.load(SeqCst), usize::from(!gate_shut));
        assert_eq!(budget.spent.load(SeqCst), 0);
        assert_eq!(permit.count(), 0);
        if gate_shut { assert_eq!(budget.fits.load(SeqCst), 0); }
        if !gate_shut {
            assert_eq!(published.len(), 1);
            assert_eq!(published[0].1.len(), 1);
            assert!(published[0].1[0].1.is_none());
        }
    }
}

#[test]
fn schedule_shuts_permit_before_a_building_worker_starts() {
    let cases = [case("a"), case("b")];
    let units = cases.each_ref().map(|case| vec![case]);
    let budget = ScriptedBudget { left: Duration::MAX, spent: AtomicUsize::new(0), first_free: false };
    let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
    let entered = Barrier::new(2);
    let (published_a, wait_a) = mpsc::channel();
    let wait_a = Mutex::new(wait_a);
    let b_declined = AtomicBool::new(false);
    let mut published = Vec::new();
    schedule(|_| false, &units, 2, &BTreeSet::new(), &permit,
        None, || None, &StopMet::default(), |unit| {
        entered.wait();
        if unit[0].id == "a" {
            permit.start(unit)?;
            permit.started();
            let (no_temp, cause) = cjin_cases::ToolFault::no_temp_folder(std::path::Path::new("/tmp/x"), &std::io::Error::other("denied"));
            return Err(RunError::from(Ending::Fatal(no_temp.error(&cause))));
        }
        wait_a.lock().unwrap().recv().unwrap();
        let start = permit.start(unit);
        b_declined.store(matches!(start, Err(RunError { ending: Ending::NotStarted { .. }, .. })), SeqCst);
        start?;
        permit.started();
        Ok(vec![pass()])
    }, |_, _| {}, 0, |index, attempts, _| {
        if index == 0 { published_a.send(()).unwrap(); }
        published.push((index, attempts));
        true
    });
    assert_eq!(permit.count(), 1);
    assert_eq!(budget.spent.load(SeqCst), 1);
    assert!(b_declined.load(SeqCst));
    let b = published.iter().find(|(index, _)| *index == 1).unwrap();
    assert_eq!(b.1.len(), 1);
    assert!(b.1[0].1.is_none());
}

#[test]
fn schedule_publishes_a_kept_run_with_its_late_fault_once() {
    let case = TestCase { id: "a".into(), runner: "p".into(), kind: TestKind::Pytest { node: "a".into() } };
    let met = MetFault::new("swift", "swift test", "wait failed", "tool-failed", Instant::now());
    let mut published = Vec::new();
    schedule(|_| false, &[vec![&case]], 1, &BTreeSet::new(), &Allowance::new(&Unbounded, &ChecksPassed),
        None, || None, &StopMet::default(), |_| Err(RunError::from(Ending::Bounded {
            message: "time".into(), stop: StopKind::Bound,
        }).with_kept(vec![Some(pass())]).with_fault(Some(met.clone()))), |_, _| {}, 0, |index, batch, late| {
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
    let cases = [case("started"), case("refused")];
    let units = cases.each_ref().map(|case| vec![case]);
    let mut published = Vec::new();
    let permit = Allowance::new(&Unbounded, &ChecksPassed);
    let stop = schedule(|_| false, &units, 1, &BTreeSet::new(), &permit,
        None, || None, &StopMet::default(), |unit| {
            if unit[0].id == "refused" {
                return Err(RunError::from(Ending::NeverStarted { message: "time".into(), stop: StopKind::Bound }));
            }
            permit.start(unit)?;
            permit.started();
            Ok(vec![pass()])
        }, |_, _| {}, 0, |index, attempts, _| {
            published.push((index, attempts));
            true
        });
    assert_eq!((permit.count(), stop), (1, None));
    assert_eq!(published.len(), 2);
    assert!(matches!(&published[0].1[0].1, Some(Ok(run)) if run.outcome == "pass"));
    assert!(matches!(&published[1].1[0].1, Some(Err(RunError { ending: Ending::NeverStarted { stop: StopKind::Bound, .. }, .. }))));
}

#[test]
fn schedule_stops_launching_and_publishes_the_finished_unit() {
    let cases = [case("first"), case("second"), case("third")];
    let units: Vec<_> = cases.iter().map(|case| vec![case]).collect();
    let told = Instant::now();
    let stopped = AtomicBool::new(false);
    let launched = Mutex::new(Vec::new());
    let mut published = Vec::new();
    let permit = Allowance::new(&Unbounded, &ChecksPassed);
    let stop = schedule(|_| false, &units, 1, &BTreeSet::new(), &permit,
        None, || stopped.load(SeqCst).then_some(told), &StopMet::default(), |unit| {
            permit.start(unit)?;
            permit.started();
            launched.lock().unwrap().push(unit[0].id.clone());
            stopped.store(true, SeqCst);
            Ok(vec![pass()])
        }, |_, _| {}, 0, |index, attempts, _| {
            published.push((index, attempts.into_iter().map(|(_, a)| a.map(|r| r.unwrap().outcome)).collect::<Vec<_>>()));
            true
        });
    assert_eq!((permit.count(), stop), (1, Some(StopKind::Refused)));
    assert_eq!(*launched.lock().unwrap(), ["first"]);
    assert_eq!(published, [(0, vec![Some("pass".to_string())])]);
}

#[test]
fn schedule_names_the_stop_that_kept_a_unit_from_launching() {
    struct StopBudget { stopped: AtomicBool, answer: bool }
    impl Budget for StopBudget {
        fn fits(&self, _: Duration) -> bool {
            self.stopped.store(true, SeqCst);
            self.answer
        }
        fn spend(&self) {}
    }
    let case = TestCase { id: "a".into(), runner: "p".into(), kind: TestKind::Pytest { node: "a".into() } };
    let units = [vec![&case]];
    let base = Instant::now();
    let hour = |count: u64| base + Duration::from_secs(3600 * count);
    let mut failed = Vec::new();
    for (label, deadline, told, told_by_fits, answer, expected) in [
        ("bound passed before a later told stop", Some(base), Some(hour(1)), false, true, (0, Some(StopKind::Bound))),
        ("told stop before the bound", Some(hour(1)), Some(base), false, true, (0, Some(StopKind::Refused))),
        ("told before the bound while fits answers no", Some(hour(1)), Some(base), true, false, (0, Some(StopKind::Refused))),
        ("told before the bound while fits answers yes", Some(hour(1)), Some(base), true, true, (0, Some(StopKind::Refused))),
        ("told after the bound while fits answers no", Some(hour(1)), Some(hour(2)), true, false, (0, Some(StopKind::Bound))),
        ("bound passed, no stop", Some(base), None, false, true, (0, Some(StopKind::Bound))),
        ("first launch despite no room", None, None, false, false, (1, None)),
    ] {
        let budget = StopBudget { stopped: AtomicBool::new(!told_by_fits), answer };
        let first = ScriptedBudget { left: Duration::ZERO, spent: AtomicUsize::new(0), first_free: true };
        let permit = Allowance::new(if deadline.is_none() && told.is_none() { &first } else { &budget }, &ChecksPassed);
        let durations = BTreeMap::from([("a".into(), 1000)]);
        permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
        let stop = schedule(|_| false, &units, 1, &BTreeSet::new(), &permit,
            deadline, || told.filter(|_| budget.stopped.load(SeqCst)), &StopMet::default(),
            |unit| { permit.start(unit)?; permit.started(); Ok(vec![pass()]) }, |_, _| {}, 0, |_, _, _| true);
        let started = (permit.count(), stop);
        if started != expected { failed.push((label, started)); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn schedule_launches_no_picked_unit_after_the_gate_shut() {
    struct ClosingPermit<'a> { inner: Allowance<'a>, b_checked: AtomicBool }
    impl Permit for ClosingPermit<'_> {
        fn open(&self, durations: &BTreeMap<String, i64>, file_durations: &BTreeMap<String, i64>, files: &BTreeMap<String, String>) {
            self.inner.open(durations, file_durations, files);
        }
        fn head(&self, cases: &[&TestCase]) { self.inner.head(cases); }
        fn checks_passed(&self) -> bool { self.inner.checks_passed() }
        fn fits(&self, cases: &[&TestCase]) -> bool {
            let fits = self.inner.fits(cases);
            if cases.iter().any(|case| case.id == "b") {
                self.b_checked.store(true, SeqCst);
                self.inner.shut(Instant::now());
            }
            fits
        }
        fn start(&self, cases: &[&TestCase]) -> Result<(), RunError> { self.inner.start(cases) }
        fn first_granted(&self) -> Option<Instant> { self.inner.first_granted() }
        fn started(&self) { self.inner.started(); }
        fn count(&self) -> usize { self.inner.count() }
        fn halt(&self) { self.inner.halt(); }
        fn shut(&self, at: Instant) { self.inner.shut(at); }
        fn shut_at(&self) -> Option<Instant> { self.inner.shut_at() }
    }
    let cases = [case("a"), case("b")];
    let units = cases.each_ref().map(|case| vec![case]);
    let permit = ClosingPermit { inner: Allowance::new(&Unbounded, &ChecksPassed), b_checked: AtomicBool::new(false) };
    let durations = BTreeMap::from([("a".into(), 1), ("b".into(), 2)]);
    permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
    let launched = Mutex::new(Vec::new());
    let mut published = Vec::new();
    let stop = schedule(|_| false, &units, 1, &BTreeSet::new(), &permit,
        None, || None, &StopMet::default(), |unit| {
            launched.lock().unwrap().push(unit[0].id.clone());
            permit.start(unit)?;
            permit.started();
            Ok(vec![pass()])
        }, |_, _| {}, 0, |index, attempts, _| {
            published.push((index, attempts.into_iter().map(|(_, a)| a.map(|r| r.unwrap().outcome)).collect::<Vec<_>>()));
            true
        });
    assert!(permit.b_checked.load(SeqCst));
    assert_eq!((permit.count(), stop), (1, None));
    assert_eq!(*launched.lock().unwrap(), ["a"]);
    published.sort_unstable_by_key(|(index, _)| *index);
    assert_eq!(published, [(0, vec![Some("pass".to_string())]), (1, vec![None])]);
}

#[test]
fn schedule_passes_over_the_head_when_a_later_file_fits() {
    for (seconds, jobs) in [
        (vec![100, 1], 1),
        (vec![100, 1, 200], 1),
    ] {
        let cases: Vec<_> = (0..seconds.len()).map(|i| case(&format!("p:{i}"))).collect();
        let units: Vec<_> = cases.iter().map(|case| vec![case]).collect();
        let durations: BTreeMap<_, _> = cases.iter().zip(&seconds).map(|(case, seconds)| (case.id.clone(), seconds * 1000)).collect();
        let budget = ScriptedBudget { left: Duration::from_secs(10), spent: AtomicUsize::new(0), first_free: false };
        let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
        permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
        let launched = Mutex::new(Vec::new());
        let stop = schedule(|_| false, &units, jobs, &BTreeSet::new(), &permit,
            None, || None, &StopMet::default(), |unit| {
            permit.start(unit)?;
            permit.started();
            launched.lock().unwrap().push(unit[0].id.clone());
            Ok(vec![pass()])
        }, |_, _| {}, 0, |_, _, _| true);
        let mut launched = launched.into_inner().unwrap();
        launched.sort();
        assert_eq!(launched, ["p:1"], "seconds={seconds:?} jobs={jobs}");
        assert_eq!(permit.count(), 1, "seconds={seconds:?} jobs={jobs}");
        assert_eq!(budget.spent.load(SeqCst), 1, "seconds={seconds:?} jobs={jobs}");
        assert_eq!(stop, Some(StopKind::PassedOver), "seconds={seconds:?} jobs={jobs}");
    }
}

fn held_after_fitting_build_fails(same_root: bool) -> (Option<StopKind>, Vec<String>, Vec<(usize, Vec<&'static str>)>) {
    let cases = [case("p:0"), case("p:1")];
    let units: Vec<_> = cases.iter().map(|case| vec![case]).collect();
    let durations = BTreeMap::from([(cases[0].id.clone(), 100_000), (cases[1].id.clone(), 1_000)]);
    let roots = BTreeMap::from([
        (cases[0].id.clone(), "first".to_string()),
        (cases[1].id.clone(), if same_root { "first" } else { "second" }.to_string()),
    ]);
    let failed = crate::failed_roots::FailedRoots::new(&roots);
    let budget = ScriptedBudget { left: Duration::from_secs(10), spent: AtomicUsize::new(0), first_free: false };
    let permit = Allowance::new(&budget, &ChecksPassed);
    permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
    let launched = Mutex::new(Vec::new());
    let mut published = Vec::new();
    let stop = schedule(|unit| unit.iter().any(|case| failed.contains(case)), &units, 1, &BTreeSet::new(), &permit,
        None, || None, &StopMet::default(), |unit| failed.attempt(unit[0], || {
            if unit[0].id == "p:1" {
                return Err(RunError::from(Ending::Fatal("1:build failed".into())));
            }
            permit.start(unit)?;
            permit.started();
            launched.lock().unwrap().push(unit[0].id.clone());
            Ok(vec![pass()])
        }), |_, _| {}, 0, |index, attempts, _| {
            published.push((index, attempts.into_iter().map(|(_, result)| match result {
                None => "pending",
                Some(Ok(_)) => "pass",
                Some(Err(RunError { ending: Ending::Fatal(_), .. })) => "build-failed",
                Some(Err(_)) => "error",
            }).collect()));
            true
        });
    published.sort_unstable_by_key(|(index, _)| *index);
    (stop, launched.into_inner().unwrap(), published)
}

#[test]
fn schedule_held_after_fitting_build_fails_in_a_different_root() {
    let (stop, launched, published) = held_after_fitting_build_fails(false);
    assert_eq!(launched, ["p:0"]);
    assert_eq!(stop, None);
    assert_eq!(published, [(0, vec!["pass"]), (1, vec!["build-failed"])]);
}

#[test]
fn schedule_held_after_fitting_build_fails_in_the_same_root() {
    let (stop, launched, published) = held_after_fitting_build_fails(true);
    assert!(launched.is_empty());
    assert_eq!(stop, None);
    assert_eq!(published, [(0, vec!["pending"]), (1, vec!["build-failed"])]);
}

#[test]
fn schedule_passes_over_the_next_file_after_a_failed_build_when_a_later_file_fits() {
    for (jobs, exclusive) in [(1, vec![]), (2, vec!["p:0", "p:1"])] {
        let cases: Vec<_> = (0..3).map(|i| case(&format!("p:{i}"))).collect();
        let units: Vec<_> = cases.iter().map(|case| vec![case]).collect();
        let durations: BTreeMap<_, _> = cases.iter().zip([1, 100, 5]).map(|(case, seconds)| (case.id.clone(), seconds * 1000)).collect();
        let exclusive: BTreeSet<_> = exclusive.into_iter().map(String::from).collect();
        let budget = ScriptedBudget { left: Duration::from_secs(10), spent: AtomicUsize::new(0), first_free: false };
        let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
        permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
        let launched = Mutex::new(Vec::new());
        let mut published = Vec::new();
        let stop = schedule(|_| false, &units, jobs, &exclusive, &permit,
            None, || None, &StopMet::default(), |unit| {
            if unit[0].id == "p:0" {
                return Err(RunError::from(Ending::Pending { message: "build failed".into(), fault: Some("build failed".into()),
                    tracer_fault: false, unkept: None, retry_on_change: None, reads: vec![] }));
            }
            permit.start(unit)?;
            permit.started();
            launched.lock().unwrap().push(unit[0].id.clone());
            Ok(vec![pass()])
        }, |_, _| {}, 0, |index, attempts, _| { published.push((index, attempts)); true });
        assert_eq!(stop, Some(StopKind::PassedOver), "jobs={jobs} exclusive={exclusive:?}");
        published.sort_unstable_by_key(|(index, _)| *index);
        assert_eq!(launched.into_inner().unwrap(), ["p:2"], "jobs={jobs} exclusive={exclusive:?}");
        assert!(matches!(&published[0].1[0].1, Some(Err(RunError { ending: Ending::Pending { fault: Some(_), .. }, .. }))), "jobs={jobs}");
        assert!(published[1].1[0].1.is_none(), "jobs={jobs}");
        assert!(matches!(&published[2].1[0].1, Some(Ok(_))), "jobs={jobs}");
        assert_eq!(permit.count(), 1, "jobs={jobs}");
        assert_eq!(budget.spent.load(SeqCst), 1, "jobs={jobs}");
    }
}

#[test]
fn schedule_gives_a_tied_first_launch_to_the_earliest_unit() {
    let cases = [case("p:0"), case("p:1")];
    let units: Vec<_> = cases.iter().map(|case| vec![case]).collect();
    let durations: BTreeMap<_, _> = cases.iter().map(|case| (case.id.clone(), 20_000)).collect();
    let budget = ScriptedBudget { left: Duration::from_secs(10), spent: AtomicUsize::new(0), first_free: false };
    let permit = Allowance::new(&budget, &cjin_runner::ChecksPassed);
    permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
    let launched = Mutex::new(Vec::new());
    let mut published = Vec::new();
    let stop = schedule(|_| false, &units, 1, &BTreeSet::new(), &permit,
        None, || None, &StopMet::default(), |unit| {
        permit.start(unit)?;
        permit.started();
        launched.lock().unwrap().push(unit[0].id.clone());
        Ok(vec![pass()])
    }, |_, _| {}, 0, |index, attempts, _| { published.push((index, attempts)); true });
    published.sort_unstable_by_key(|(index, _)| *index);
    assert_eq!(stop, Some(StopKind::PassedOver));
    assert_eq!(launched.into_inner().unwrap(), ["p:0"]);
    assert!(published[1].1[0].1.is_none());
    assert_eq!(permit.count(), 1);
}

#[test]
fn schedule_orders_store_latch_and_deadline() {
    let deadline = Instant::now() - Duration::from_secs(2);
    for (at, expected) in [
        (deadline - Duration::from_millis(1), None),
        (deadline, Some(StopKind::Bound)),
        (deadline + Duration::from_millis(1), Some(StopKind::Bound)),
    ] {
        let cases = [case("a"), case("b")];
        let units = cases.each_ref().map(|case| vec![case]);
        let permit = Allowance::new(&Unbounded, &ChecksPassed);
        permit.shut(at);
        let mut pending = [true, true];
        let launched = AtomicUsize::new(0);
        let stop = schedule(|_| false, &units, 1, &BTreeSet::new(), &permit,
            Some(deadline), || None, &StopMet::default(), |_| {
                launched.fetch_add(1, SeqCst);
                Ok(vec![pass()])
            }, |_, _| {}, 0, |index, attempts, _| {
                pending[index] &= attempts.iter().all(|(_, result)| result.is_none());
                true
            });
        assert_eq!(stop, expected, "at={at:?}");
        assert_eq!(launched.load(SeqCst), 0);
        assert_eq!(pending, [true, true]);
    }
}

#[test]
fn schedule_first_launch_stays_with_the_earliest_file() {
    let cases = [case("group0"), case("group1")];
    let units = cases.each_ref().map(|case| vec![case]);
    let durations = BTreeMap::from([("group0".into(), 50_000), ("group1".into(), 1_000)]);
    let budget = ScriptedBudget { left: Duration::ZERO, spent: AtomicUsize::new(0), first_free: false };
    let permit = Allowance::new(&budget, &ChecksPassed);
    permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
    let launched = Mutex::new(Vec::new());
    let stop = schedule(|_| false, &units, 1, &BTreeSet::new(), &permit,
        None, || None, &StopMet::default(), |unit| {
            permit.start(unit)?;
            permit.started();
            launched.lock().unwrap().push(unit[0].id.clone());
            Ok(vec![pass()])
        }, |_, _| {}, 0, |_, _, _| true);
    assert_eq!(launched.into_inner().unwrap(), ["group0"]);
    assert_eq!(permit.count(), 1);
    assert_eq!(stop, Some(StopKind::PassedOver));
}

#[test]
fn schedule_moves_the_head_to_the_next_file_after_a_failed_build() {
    let cases = [case("first"), case("large"), case("small")];
    let units = cases.each_ref().map(|case| vec![case]);
    let durations = BTreeMap::from([("first".into(), 50_000), ("large".into(), 20_000), ("small".into(), 1_000)]);
    let budget = ScriptedBudget { left: Duration::ZERO, spent: AtomicUsize::new(0), first_free: false };
    let permit = Allowance::new(&budget, &ChecksPassed);
    permit.open(&durations, &BTreeMap::new(), &BTreeMap::new());
    let launched = Mutex::new(Vec::new());
    let stop = schedule(|_| false, &units, 1, &BTreeSet::new(), &permit,
        None, || None, &StopMet::default(), |unit| {
            if unit[0].id == "first" {
                return Err(RunError::from(Ending::Fatal("1:Cargo build failed".into())));
            }
            permit.start(unit)?;
            permit.started();
            launched.lock().unwrap().push(unit[0].id.clone());
            Ok(vec![pass()])
        }, |_, _| {}, 0, |_, _, _| true);
    assert_eq!(launched.into_inner().unwrap(), ["large"]);
    assert_eq!(permit.count(), 1);
    assert_eq!(stop, Some(StopKind::PassedOver));
}

#[test]
fn schedule_keeps_a_unit_pending_when_the_store_shuts_before_a_stop_at_fit() {
    let case = case("a");
    let told = Instant::now();
    let store = told - Duration::from_millis(1);
    let gates = AtomicUsize::new(0);
    let mut pending = Vec::new();
    let permit = Allowance::new(&Unbounded, &ChecksPassed);
    let stop = schedule(|_| false, &[vec![&case]], 1, &BTreeSet::new(), &permit, None, || {
            if gates.fetch_add(1, SeqCst) >= 2 {
                permit.shut(store);
                Some(told)
            } else {
                None
            }
        }, &StopMet::default(),
        |_| panic!("store shut before launch"), |_, _| {}, 0, |_, batch, _| {
            pending.extend(batch);
            true
        });
    assert_eq!(stop, None);
    assert!(matches!(pending.as_slice(), [(0, None)]));
}
