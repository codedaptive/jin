use super::settle_wait;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn latest_whole_second() -> SystemTime {
    let (mut low, mut high) = (0u64, u64::MAX);
    while low < high {
        let mid = low + (high - low).div_ceil(2);
        if UNIX_EPOCH.checked_add(Duration::from_secs(mid)).is_some() { low = mid } else { high = mid - 1 }
    }
    UNIX_EPOCH + Duration::from_secs(low)
}

#[test]
fn waits_only_for_a_whole_second_stamp_still_inside_its_margin() {
    let at = |secs, nanos| UNIX_EPOCH + Duration::new(secs, nanos);
    let rows = [
        ("sub-second stamp 50 ms ago", at(1_700_000_000, 450_000_000), at(1_700_000_000, 500_000_000), None),
        ("sub-second stamp in the future", at(1_700_000_001, 250_000_000), at(1_700_000_000, 500_000_000), None),
        ("whole-second stamp 0.5 s ago", at(1_700_000_000, 0), at(1_700_000_000, 500_000_000), Some(Duration::new(1, 500_000_001))),
        ("whole-second stamp 3 s ago", at(1_699_999_997, 0), at(1_700_000_000, 0), None),
        ("whole-second stamp exactly 2 s ago", at(1_699_999_998, 0), at(1_700_000_000, 0), Some(Duration::from_nanos(1))),
        ("whole-second stamp just past 2 s ago", at(1_699_999_998, 0), at(1_700_000_000, 100), None),
        ("whole-second stamp one hour ahead", at(1_700_003_600, 0), at(1_700_000_000, 0), Some(Duration::new(3_602, 1))),
        ("overflow", latest_whole_second(), at(1_700_000_000, 0), Some(Duration::MAX)),
    ];
    for (label, changed, now, expected) in rows {
        assert_eq!(settle_wait(changed, now), expected, "{label}");
    }
}
