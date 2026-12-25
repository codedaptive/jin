use super::ting_until;
use std::time::{Duration, Instant};

#[test]
fn ting_until_is_300_s_from_the_start() {
    let now = Instant::now() + Duration::from_secs(1000);
    let secs = Duration::from_secs;
    for (elapsed, expected) in [
        (secs(0), now + secs(300)),
        (secs(30), now + secs(270)),
        (secs(300), now),
        (secs(400), now - secs(100)),
    ] {
        assert_eq!(ting_until(now, elapsed), expected, "{elapsed:?}");
    }
}
