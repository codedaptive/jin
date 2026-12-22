// codechi:test zut
use crate::round_up_secs::round_up_secs;
use std::time::Duration;

#[test]
fn rounds_up_to_at_least_one_second() {
    for (millis, expected) in [(0, 1), (1, 1), (1000, 1), (1001, 2), (2800, 3)] {
        assert_eq!(round_up_secs(Duration::from_millis(millis)), expected, "{millis} ms");
    }
}
