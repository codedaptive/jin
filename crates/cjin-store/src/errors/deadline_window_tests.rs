// codechi:test zut
use super::{Deadline, Duration};
use std::time::Instant;

#[test]
fn window_replaces_spent_across_clones() {
    let hour = Duration::from_secs(3600);
    let deadline = Deadline::new(Duration::from_secs(1));
    let clone = deadline.clone();
    deadline.spend(Instant::now() - hour);
    for (total, expected) in [
        (Duration::ZERO, Err("x: the store's reads passed their 0 s budget".to_owned())),
        (hour, Ok(())),
    ] {
        clone.window(total);
        assert_eq!(deadline.check("x", Instant::now()).map_err(|e| e.reason), expected, "{total:?}");
    }
}

#[test]
fn window_starts_at_the_first_check_before_it_was_set() {
    let deadline = Deadline::new(Duration::MAX);
    let clone = deadline.clone();
    assert_eq!(deadline.check("x", Instant::now() - Duration::from_secs(2)), Ok(()));
    clone.window(Duration::from_secs(1));
    assert_eq!(clone.check("x", Instant::now()).unwrap_err().reason,
        "x: the store's reads passed their 1 s budget");
}
