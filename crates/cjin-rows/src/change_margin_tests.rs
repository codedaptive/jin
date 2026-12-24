// codechi:test zut
use crate::change_margin;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn change_margin_is_100_ms_for_a_sub_second_time_and_2_s_otherwise() {
    let whole = UNIX_EPOCH + Duration::from_secs(1_000_000);
    let rows = [
        ("whole second", whole, Duration::from_secs(2)),
        ("150 ms past a whole second", whole + Duration::from_millis(150), Duration::from_millis(100)),
    ];
    for (label, time, expected) in rows {
        assert_eq!(change_margin(time), expected, "{label}");
    }
}
