use std::time::{Duration, UNIX_EPOCH};

use super::millis_since_epoch::millis_since_epoch;

#[test]
fn a_time_reads_as_its_milliseconds_since_the_epoch() {
    assert_eq!(millis_since_epoch(UNIX_EPOCH + Duration::from_millis(1_234_567)), 1_234_567);
    assert_eq!(millis_since_epoch(UNIX_EPOCH + Duration::from_micros(1_999)), 1);
}

#[test]
fn a_time_before_the_epoch_reads_zero() {
    assert_eq!(millis_since_epoch(UNIX_EPOCH - Duration::from_secs(5)), 0);
}
