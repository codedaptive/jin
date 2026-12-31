use super::own_limit_fault;
use std::time::{Duration, Instant};

#[test]
fn own_limit_fault_carries_the_deadline_and_meeting_time() {
    let met = Instant::now();
    let mut failed = Vec::new();
    for (what, seconds, reason, slower, cause) in [
        ("cargo build", 0, "build-timeout", "[limits] build = \"1m\" in jin.toml", "cargo build was stopped at the 0 s deadline, with every process it started."),
        ("listing", 30, "listing-timeout", "[limits] build = \"1m\" in jin.toml", "listing was stopped at the 30 s deadline, with every process it started."),
        ("swift build", 31, "build-timeout", "[limits] build = \"2m\" in jin.toml", "swift build was stopped at the 31 s deadline, with every process it started."),
        ("build", 90, "listing-timeout", "[limits] build = \"3m\" in jin.toml", "build was stopped at the 90 s deadline, with every process it started."),
    ] {
        let result = std::panic::catch_unwind(|| {
            let limit = Duration::from_secs(seconds);
            let actual = own_limit_fault(what, limit, reason, met);
            assert_eq!(actual.fault.reason, reason);
            assert_eq!(actual.fault.slower_path, slower);
            assert_eq!(actual.cause, cause);
            assert_eq!(actual.met, met);
            assert_eq!(crate::stopped_text(what, limit, false, reason), actual.fault.error(&actual.cause));
        });
        if result.is_err() { failed.push((what, seconds)); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
