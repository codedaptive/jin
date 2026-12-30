// codechi:test zut
use crate::{Allowance, Budget, ChecksPassed, Ending, Permit, RunError, Unbounded};
use cjin_cases::{TestCase, TestKind};
use std::collections::BTreeMap;
use std::time::Duration;

#[test]
fn unbounded_fits_any_need() {
    for need in [Duration::ZERO, Duration::MAX] {
        assert!(Unbounded.fits(need), "{need:?}");
    }
}

#[test]
fn the_unbounded_allowance_counts_starts_and_obeys_shut() {
    let case = TestCase { id: "p:a".into(), runner: "p".into(), kind: TestKind::Pytest { node: "a".into() } };
    let permit = Allowance::new(&Unbounded, &ChecksPassed);
    permit.open(&BTreeMap::from([("p:a".into(), i64::MAX)]), &BTreeMap::new(), &BTreeMap::new());
    assert!(permit.fits(&[&case]));
    assert!(permit.start(&[&case]).is_ok());
    permit.started();
    permit.started();
    assert_eq!(permit.count(), 2);
    permit.shut(std::time::Instant::now());
    assert!(!permit.fits(&[&case]));
    assert_eq!(permit.start(&[&case]).unwrap_err(), RunError::from(Ending::NotStarted {
        message: "p:a was not started: this call stopped launching; it runs on the next call.".into(),
    }));
}
