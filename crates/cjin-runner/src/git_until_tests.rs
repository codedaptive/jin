// codechi:test zut
use super::git_until;
use std::time::{Duration, Instant};

#[test]
fn git_until_takes_the_bound_only_when_it_comes_first() {
    let now = Instant::now();
    let at = |seconds| now + Duration::from_secs(seconds);
    for (row, limit, bound, expected) in [
        ("no bound", 60, None, (at(60), false)),
        ("earlier bound", 60, Some(at(10)), (at(10), true)),
        ("later bound", 60, Some(at(120)), (at(60), false)),
        ("equal bound", 60, Some(at(60)), (at(60), false)),
        ("passed bound", 60, Some(now), (now, true)),
    ] {
        assert_eq!(git_until(now, Duration::from_secs(limit), bound), expected, "{row}");
    }
}
