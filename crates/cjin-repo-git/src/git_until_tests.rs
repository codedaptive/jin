use std::time::{Duration, Instant};

#[test]
fn git_until() {
    let now = Instant::now();
    let at = |seconds| now + Duration::from_secs(seconds);
    for (row, limit, bound, expected) in [
        ("no bound", 60, None, (at(60), false)),
        ("earlier bound", 60, Some(at(10)), (at(10), true)),
        ("later bound", 60, Some(at(120)), (at(60), false)),
        ("equal bound", 60, Some(at(60)), (at(60), false)),
        ("short limit", 1, None, (at(1), false)),
    ] {
        assert_eq!(crate::git_until::git_until(now, Duration::from_secs(limit), bound), expected, "{row}");
    }
}
