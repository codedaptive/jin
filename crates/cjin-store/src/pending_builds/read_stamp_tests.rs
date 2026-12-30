use crate::PendingBuilds;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn stamps_a_read_with_the_run_end_to_the_second() {
    for (name, since_epoch, expected) in [
        ("whole second", Duration::from_secs(1_735_689_600), "2025-01-01T00:00:00Z"),
        ("inside the second", Duration::from_millis(1_735_689_600_900), "2025-01-01T00:00:00Z"),
    ] {
        let builds = PendingBuilds { ended_at: UNIX_EPOCH + since_epoch, reads: vec![], writes: vec![] };
        assert_eq!(builds.read_stamp(), expected, "{name}");
    }
}
