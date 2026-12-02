use std::time::Duration;

use crate::alive_line::alive_line;

#[test]
fn minutes_and_padded_seconds() {
    assert_eq!(
        alive_line("cargo", Duration::from_secs(125), 12345),
        "ccjin: cargo still running, 2m05s, 12345 bytes of output"
    );
}

#[test]
fn under_a_minute_reads_zero_minutes() {
    assert_eq!(
        alive_line("make", Duration::from_millis(9_900), 0),
        "ccjin: make still running, 0m09s, 0 bytes of output"
    );
}

#[test]
fn past_an_hour_adds_hours_and_pads_minutes() {
    assert_eq!(
        alive_line("pytest", Duration::from_secs(3600 + 4 * 60 + 7), 7),
        "ccjin: pytest still running, 1h04m07s, 7 bytes of output"
    );
}

#[test]
fn just_under_an_hour_has_no_hours() {
    assert_eq!(alive_line("x", Duration::from_secs(3599), 1), "ccjin: x still running, 59m59s, 1 bytes of output");
}
