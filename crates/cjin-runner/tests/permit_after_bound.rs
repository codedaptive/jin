// codechi:test zit
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{Allowance, Budget, Ending, Guard, Permit, RunError, StopKind};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

struct ClosedGuard;

impl Guard for ClosedGuard {
    fn passed(&self) -> bool {
        false
    }
}

struct CountingBudget(AtomicUsize);

impl Budget for CountingBudget {
    fn fits(&self, _: Duration) -> bool {
        true
    }

    fn spend(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn start_after_bound_names_bound_with_guard_closed() {
    let budget = CountingBudget(AtomicUsize::new(0));
    let permit = Allowance::new(&budget, &ClosedGuard);
    let case = TestCase {
        id: "p:test.py::test_case".into(),
        runner: "p".into(),
        kind: TestKind::Pytest { node: "test.py::test_case".into() },
    };
    cjin_runner::bound_invocation(Instant::now());

    let result = permit.start(&[&case]);
    assert!(matches!(&result, Err(RunError { ending: Ending::NeverStarted { stop: StopKind::Bound, .. }, faults, .. }) if faults.is_empty()), "{result:?}");
    assert_eq!(budget.0.load(Ordering::SeqCst), 0);
    assert_eq!(permit.first_granted(), None);
}
