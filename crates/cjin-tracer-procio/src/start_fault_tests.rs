// codechi:test zut
use super::start_fault::start_fault;
use cjin_tracer::StartFault;
use procio::Outcome;
use std::time::{Duration, Instant};

#[test]
fn only_a_failed_start_carries_a_fault() {
    let met = Instant::now() + Duration::from_secs(7);
    let fault = |reason: &str, cause: &str| Some(StartFault { reason: reason.into(), cause: cause.into(), met });
    for (outcome, expected) in [
        (Outcome::NotInstalled, fault("tool-missing", "not installed")),
        (Outcome::CouldNotStart { reason: "permission denied".into() }, fault("tool-failed", "permission denied")),
        (Outcome::CouldNotFinish { reason: "could not wait for x".into(), met }, None),
        (Outcome::Exited { code: 1 }, None),
        (Outcome::NotLaunched, None),
        (Outcome::OverLimit, None),
    ] {
        assert_eq!(start_fault(&outcome, met), expected, "{outcome:?}");
    }
}
