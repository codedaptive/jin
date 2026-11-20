use std::time::Duration;

use crate::parse_cpu_time::parse_cpu_time;

fn ms(m: u64) -> Option<Duration> {
    Some(Duration::from_millis(m))
}

#[test]
fn macos_minutes_and_fraction() {
    assert_eq!(parse_cpu_time("0:00.03"), ms(30));
    // Minutes past 59 with no hours field: 115 * 60 + 47.33 s.
    assert_eq!(parse_cpu_time("115:47.33"), ms(6_947_330));
}

#[test]
fn linux_hours_and_days() {
    assert_eq!(parse_cpu_time("00:01:02"), ms(62_000));
    // 1 day, 2 h, 3 min, 4 s.
    assert_eq!(parse_cpu_time("1-02:03:04"), ms(93_784_000));
}

#[test]
fn fraction_digits_are_read_by_place() {
    assert_eq!(parse_cpu_time("0:01.5"), ms(1_500));
    assert_eq!(parse_cpu_time("0:00.0000000019"), Some(Duration::from_nanos(1)));
}

#[test]
fn malformed_is_none() {
    for bad in [
        "", "5", "1:2:3:4", "1-02:03", "a:00", "0:0x", "0:00.", ":00", "0:", "+1:00", "1-", "-1:00:00", "0:00.3a",
        "0: 01",
    ] {
        assert_eq!(parse_cpu_time(bad), None, "{bad:?}");
    }
}
