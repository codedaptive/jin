use super::parse_boot_time::parse_boot_time;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn reads_boot_time_from_proc_stat() {
    for (text, expected) in [
        (
            "cpu  10 0 3 99\ncpu0 10 0 3 99\nbtime 1700000000\nprocesses 31\n",
            Some(UNIX_EPOCH + Duration::from_secs(1_700_000_000)),
        ),
        ("cpu  10 0 3 99\nprocesses 31\n", None),
        ("btime x\n", None),
    ] {
        assert_eq!(parse_boot_time(text), expected, "{text}");
    }
}
