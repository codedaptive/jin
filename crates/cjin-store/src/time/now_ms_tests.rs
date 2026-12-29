// codechi:test zut
use super::now_ms;
use std::time::{SystemTime, UNIX_EPOCH};

#[test]
fn now_ms_lies_between_two_clock_readings() {
    let reading = || i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis()).unwrap();
    let before = reading();
    let now = now_ms();
    let after = reading();
    assert!(before <= now && now <= after, "{before} <= {now} <= {after}");
}
