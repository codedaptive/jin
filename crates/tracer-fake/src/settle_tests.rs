use super::deadline;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

fn at(secs: u64, nanos: u32) -> SystemTime {
    UNIX_EPOCH + Duration::new(secs, nanos)
}

#[test]
fn deadline_is_the_latest_change_plus_its_margin() {
    let rows = [
        ("empty", vec![], None),
        ("one whole-second time", vec![at(1000, 0)], Some(at(1002, 0))),
        ("one fine time", vec![at(1000, 500)], Some(at(1000, 100_000_500))),
        ("coarse beside a newer fine", vec![at(1000, 0), at(1001, 500_000_000)], Some(at(1002, 0))),
        ("two fine times", vec![at(1000, 250_000_000), at(1001, 500_000_000)], Some(at(1001, 600_000_000))),
    ];
    for (row, times, expected) in rows {
        assert_eq!(deadline(times), expected, "row: {row}");
    }
}
