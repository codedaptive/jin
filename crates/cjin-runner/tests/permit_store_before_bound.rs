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
fn start_orders_the_store_shut_against_the_bound() {
    let deadline = Instant::now() - Duration::from_secs(1);
    cjin_runner::bound_invocation(deadline);
    let case = TestCase { id: "p:test.py::test_case".into(), runner: "p".into(),
        kind: TestKind::Pytest { node: "test.py::test_case".into() } };
    for (at, before) in [(deadline - Duration::from_millis(1), true), (deadline, false)] {
        let budget = CountingBudget(AtomicUsize::new(0));
        let permit = Allowance::new(&budget, &ClosedGuard);
        permit.shut(at);
        let result = permit.start(&[&case]);
        if before {
            assert!(matches!(&result, Err(RunError { ending: Ending::NotStarted { message }, .. })
                if message.contains("store and Ting checks have not passed")), "{result:?}");
        } else {
            assert!(matches!(&result, Err(RunError { ending: Ending::NeverStarted { stop: StopKind::Bound, .. }, faults, .. })
                if faults.is_empty()), "{result:?}");
        }
        assert_eq!(budget.0.load(Ordering::SeqCst), 0);
        assert_eq!(permit.first_granted(), None);
        assert_eq!(permit.count(), 0);
    }
}
