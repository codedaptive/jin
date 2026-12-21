use super::ting_until;
use std::time::{Duration, Instant};

#[test]
fn ting_until_never_passes_within() {
    let now = Instant::now() + Duration::from_secs(1000);
    let secs = Duration::from_secs;
    for (elapsed, within, expected) in [
        (secs(0), None, now + secs(300)),
        (secs(30), None, now + secs(270)),
        (secs(30), Some(now + secs(120)), now + secs(120)),
        (secs(30), Some(now + secs(600)), now + secs(270)),
        (secs(30), Some(now - secs(5)), now - secs(5)),
    ] {
        assert_eq!(ting_until(now, elapsed, within), expected, "{elapsed:?} {within:?}");
    }
}
