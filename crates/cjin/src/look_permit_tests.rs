// codechi:test zut
use crate::look_permit::look_permit;
use cjin_cases::{TestCase, TestKind};
use cjin_runner::{Ending, RunError};

#[test]
fn look_permit_never_grants_a_start() {
    let case = TestCase {
        id: "py:test.py::one".into(), runner: "py".into(), kind: TestKind::Pytest { node: "test.py::one".into() },
    };
    let permit = look_permit();
    for cases in [&[][..], &[&case][..]] {
        assert!(!permit.checks_passed());
        assert!(!permit.fits(cases));
        assert!(matches!(permit.start(cases), Err(RunError { ending: Ending::NotStarted { .. }, .. })), "{cases:?}");
        assert_eq!(permit.first_granted(), None);
        assert_eq!(permit.count(), 0);
    }
}
