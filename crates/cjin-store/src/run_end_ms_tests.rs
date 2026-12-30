use super::run_end_ms;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn keeps_the_run_end_in_milliseconds() {
    for (name, ended_at, expected) in [
        ("run end", UNIX_EPOCH + Duration::from_millis(1_800_000_001_234), 1_800_000_001_234),
        ("before the epoch", UNIX_EPOCH - Duration::from_secs(1), 0),
    ] {
        assert_eq!(run_end_ms(ended_at), expected, "{name}");
    }
}
