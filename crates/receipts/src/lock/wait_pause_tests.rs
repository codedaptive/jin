use std::time::Duration;

use super::wait_pause;

#[test]
fn polling_is_bounded_in_milliseconds() {
    for (interval, expected) in [(0, 1), (17, 17), (100, 50)] {
        assert_eq!(wait_pause(Duration::from_millis(interval)), Duration::from_millis(expected));
    }
}
