// codechi:test zut
use crate::read_window::window_total;
use std::time::Duration;

#[test]
fn read_window_never_ends_past_within() {
    for (elapsed, remaining, expected) in [(30, None, 300), (30, Some(120), 150), (30, Some(0), 30), (30, Some(400), 300)] {
        assert_eq!(window_total(Duration::from_secs(elapsed), remaining.map(Duration::from_secs)), Duration::from_secs(expected));
    }
}
