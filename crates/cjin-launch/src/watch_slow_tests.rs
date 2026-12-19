use super::watch_slow;
use std::cell::Cell;
use std::time::Duration;

#[test]
fn reports_at_doublings_without_replaying_missed_deadlines() {
    for (end, first_wake, expected) in [
        (29, None, vec![]),
        (45, None, vec!["ccjin: tests/a.rs still running after 30 s"]),
        (250, None, vec![
            "ccjin: tests/a.rs still running after 30 s",
            "ccjin: tests/a.rs still running after 60 s",
            "ccjin: tests/a.rs still running after 120 s",
            "ccjin: tests/a.rs still running after 240 s",
        ]),
        (250, Some(130), vec![
            "ccjin: tests/a.rs still running after 130 s",
            "ccjin: tests/a.rs still running after 240 s",
        ]),
    ] {
        let now = Cell::new(Duration::ZERO);
        let mut jump = first_wake.map(Duration::from_secs);
        let mut lines = Vec::new();
        watch_slow(
            "tests/a.rs",
            || now.get(),
            |delay| {
                now.set(now.get() + jump.take().unwrap_or(delay));
                now.get() >= Duration::from_secs(end)
            },
            |line| lines.push(line),
        );
        assert_eq!(lines, expected, "end={end}, first_wake={first_wake:?}");
    }
}
