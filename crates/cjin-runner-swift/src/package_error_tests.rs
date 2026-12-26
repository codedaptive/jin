// codechi:test zut
use super::package_error;
use cjin_runner::{BoundFaults, MetFault, RunError};
use std::time::Instant;

#[test]
fn preparation_takes_only_the_bounded_packages_fault() {
    let bound = "swift was stopped at the bound --within gave this invocation. Give a larger --within, or none.";
    let failed = "1:the Swift build of the tests of app failed: bad manifest";
    let fault = MetFault::new("swift", "swift build", "wait failed", "tool-failed", Instant::now());
    let bounded = |fault| RunError::Bounded { message: bound.into(), kept: vec![], fault };
    for (name, recorded, message, expected, left) in [
        ("same package", "app", bound, bounded(Some(fault.clone())), vec![]),
        ("other package", "lib", bound, bounded(None), vec![fault.clone()]),
        ("not a bound", "app", failed, RunError::Fatal(failed.into()), vec![fault.clone()]),
    ] {
        let faults = BoundFaults::default();
        faults.record(recorded, fault.clone());
        assert_eq!(package_error(&faults, "app")(message.into()), expected, "{name}");
        assert_eq!(faults.drain(), left, "{name}");
    }
}
