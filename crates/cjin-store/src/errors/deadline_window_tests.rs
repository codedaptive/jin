// codechi:test zut
use super::{Deadline, Duration};
use std::time::Instant;

#[test]
fn window_replaces_spent_across_clones() {
    let hour = Duration::from_secs(3600);
    let deadline = Deadline::new(Duration::from_secs(1));
    let clone = deadline.clone();
    let base = Instant::now();
    let start = base + hour;
    deadline.spend(base, start);
    for (total, now, expected) in [
        (Duration::ZERO, start, Err("x: the store's reads passed their 0 s budget".to_owned())),
        (hour, start, Ok(())),
        (hour, start + hour, Err("x: the store's reads passed their 3600 s budget".to_owned())),
    ] {
        clone.window(total);
        assert_eq!(deadline.check("x", start, now).map_err(|e| e.reason), expected, "{total:?}");
    }
}

#[test]
fn window_starts_at_the_first_check_before_it_was_set() {
    let deadline = Deadline::new(Duration::MAX);
    let clone = deadline.clone();
    let base = Instant::now();
    let end = base + Duration::from_secs(2);
    assert_eq!(deadline.check("x", base, base), Ok(()));
    clone.window(Duration::from_secs(1));
    assert_eq!(clone.check("x", end, end).unwrap_err().reason,
        "x: the store's reads passed their 1 s budget");
}
