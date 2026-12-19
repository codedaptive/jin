// codechi:test zut
use super::longer_minutes;
use std::time::Duration;

#[test]
fn longer_limit_in_whole_minutes() {
    for (seconds, minutes) in [(0, 1), (1, 1), (30, 1), (31, 2), (45, 2), (300, 10), (360, 12)] {
        assert_eq!(longer_minutes(Duration::from_secs(seconds)), minutes, "{seconds} s");
    }
}
