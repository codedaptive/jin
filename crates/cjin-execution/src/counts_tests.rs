use super::counts;
use crate::stat::Stat;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn counts_an_event_unless_the_file_changed_before_the_start_less_the_margin() {
    let started = UNIX_EPOCH + Duration::new(1_700_000_000, 500_000_000);
    let at = |secs, nanos| Stat::At(UNIX_EPOCH + Duration::new(secs, nanos));
    let rows = [
        ("sub-second ctime 150 ms before start", at(1_700_000_000, 350_000_000), false),
        ("sub-second ctime exactly 100 ms before start", at(1_700_000_000, 400_000_000), true),
        ("sub-second ctime 50 ms before start", at(1_700_000_000, 450_000_000), true),
        ("sub-second ctime after start", at(1_700_000_001, 1), true),
        ("whole-second ctime 0.5 s before start", at(1_700_000_000, 0), true),
        ("whole-second ctime 1.5 s before start", at(1_699_999_999, 0), true),
        ("whole-second ctime 2.5 s before start", at(1_699_999_998, 0), false),
        ("file gone", Stat::Gone, true),
        ("file unreadable", Stat::Unreadable, true),
        ("no change time kept", Stat::Untimed, true),
    ];
    for (label, stat, expected) in rows {
        assert_eq!(counts(stat, started), expected, "{label}");
    }
}
