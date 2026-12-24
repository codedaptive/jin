// codechi:test zut
use crate::whole_second;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn whole_second_is_true_without_a_sub_second_part_and_before_the_epoch() {
    let whole = UNIX_EPOCH + Duration::from_secs(1_000_000);
    let rows = [
        ("whole second", whole, true),
        ("one nanosecond past a whole second", whole + Duration::from_nanos(1), false),
        ("150 ms past a whole second", whole + Duration::from_millis(150), false),
        ("the epoch", UNIX_EPOCH, true),
        ("whole seconds before the epoch", UNIX_EPOCH - Duration::from_secs(5), true),
        ("sub-second before the epoch", UNIX_EPOCH - Duration::from_millis(500), true),
    ];
    for (label, time, expected) in rows {
        assert_eq!(whole_second(time), expected, "{label}");
    }
}
