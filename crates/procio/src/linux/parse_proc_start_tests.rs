use super::parse_proc_start::parse_proc_start;
use crate::LiveProcess;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn reads_start_and_parent_of_live_processes() {
    let boot = UNIX_EPOCH + Duration::from_secs(1_000);
    for (line, expected) in [
        (
            "42 (worker ) one) S 31 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 123 20",
            Some(LiveProcess {
                born: UNIX_EPOCH + Duration::from_secs(1_000) + Duration::from_millis(1_230),
                parent: 31,
            }),
        ),
        ("42 (worker) Z 31 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18 123", None),
        ("42 (worker) S 31 2 3 4 5 6 7 8 9 10 11 12 13 14 15 16 17 18", None),
    ] {
        assert_eq!(parse_proc_start(line, boot), expected, "{line}");
    }
}
