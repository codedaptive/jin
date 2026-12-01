use std::time::Duration;

use crate::hang_watch::HangWatch;

#[test]
fn the_window_given_is_the_one_watched() {
    let mut short = HangWatch::new(Duration::from_secs(3));
    let mut long = HangWatch::new(Duration::from_secs(4));
    for watch in [&mut short, &mut long] {
        assert!(!watch.observe(Duration::ZERO..Duration::ZERO, 0, Some(Duration::ZERO)));
    }
    assert!(short.observe(Duration::from_secs(3)..Duration::from_secs(3), 0, Some(Duration::ZERO)));
    assert!(!long.observe(Duration::from_secs(3)..Duration::from_secs(3), 0, Some(Duration::ZERO)));
}
