// codechi:test zut
use super::package_error;
use cjin_runner::{BoundFaults, Ending, MetFault, RunError, RunFault, StopKind};
use std::time::Instant;

#[test]
fn preparation_takes_only_the_bounded_packages_fault() {
    let bound = "swift was stopped at the bound --within gave this invocation. Give a larger --within, or none.";
    let failed = "1:the Swift build of the tests of app failed: bad manifest";
    let fault = MetFault::new("swift", "swift build", "wait failed", "tool-failed", Instant::now());
    let stopped = RunFault::Stopped(StopKind::Bound, bound.into());
    let bounded = |fault| RunError::from(Ending::Bounded { message: bound.into(), stop: StopKind::Bound }).with_fault(fault);
    for (name, recorded, error, expected, left) in [
        ("same package", "app", stopped.clone(), bounded(Some(fault.clone())), vec![]),
        ("other package", "lib", stopped, bounded(None), vec![fault.clone()]),
        ("not a bound", "app", RunFault::Failed(failed.into()), RunError::from(Ending::Fatal(failed.into())), vec![fault.clone()]),
        ("matching text only", "app", RunFault::Failed(bound.into()), RunError::from(Ending::Fatal(bound.into())), vec![fault.clone()]),
    ] {
        let faults = BoundFaults::default();
        faults.record(recorded, fault.clone());
        assert_eq!(package_error(&faults, "app")(error.into()), expected, "{name}");
        assert_eq!(BoundFaults::drain_together(&[&faults]), left, "{name}");
    }
}
