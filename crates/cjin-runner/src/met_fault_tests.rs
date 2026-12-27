// codechi:test zut
use crate::MetFault;
use std::time::{Duration, Instant};

#[test]
fn a_met_fault_carries_its_reason_slower_path_cause_and_time() {
    let met = Instant::now() + Duration::from_secs(7);
    for (cause, reason, slower_path, expected_cause) in [
        ("not installed", "tool-missing", "rustc installed, then the same command", "rustc: rustc -vV: not installed"),
        ("exited with 1", "tool-failed", "rustc -vV run by hand until it answers, then the same command",
            "rustc: rustc -vV: exited with 1"),
        ("wait failed", "internal", "the tests run by their own tool, without Jin", "rustc: rustc -vV: wait failed"),
    ] {
        let fault = MetFault::new("rustc", "rustc -vV", cause, reason, met);
        assert_eq!(fault.fault.reason, reason);
        assert_eq!(fault.fault.slower_path, slower_path, "{reason}");
        assert_eq!(fault.cause, expected_cause, "{reason}");
        assert_eq!(fault.met, met, "{reason}");
    }
}
