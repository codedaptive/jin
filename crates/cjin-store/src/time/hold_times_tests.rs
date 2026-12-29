// codechi:test zut
use crate::hold_times;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn utc_now_and_one_hour_cutoff() {
    for (seconds, now, cutoff) in [
        (1_700_000_000, "2023-11-14T22:13:20Z", "2023-11-14T21:13:20Z"),
        (1_735_689_600, "2025-01-01T00:00:00Z", "2024-12-31T23:00:00Z"),
        (1_800, "1970-01-01T00:30:00Z", "1970-01-01T00:00:00Z"),
    ] {
        assert_eq!(hold_times(UNIX_EPOCH + Duration::from_secs(seconds)), (now.into(), cutoff.into()), "{seconds}");
    }
}
