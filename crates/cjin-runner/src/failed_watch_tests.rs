// codechi:test zut
use super::failed_watch;
use crate::Waited;
use std::time::{Duration, Instant};

#[test]
fn failed_watch_answers_for_the_first_reached_event() {
    let seen = Instant::now();
    let one = seen - Duration::from_secs(1);
    let two = seen - Duration::from_secs(2);
    for (name, end, deadline, stop_at, expected) in [
        ("nothing passed", seen + Duration::from_secs(1), None, None, Err("boom".to_owned())),
        ("own end passed", one, None, None, Ok(Waited::Limit)),
        ("bound before own end", one, Some(two), None, Ok(Waited::Bound)),
        ("limit capped at bound", one + Duration::from_micros(1), Some(one), None, Ok(Waited::Bound)),
        ("own end before bound", two, Some(one), None, Ok(Waited::Limit)),
        ("stop before own end", one, None, Some(two), Ok(Waited::Told)),
        ("stop after own end", two, None, Some(one), Ok(Waited::Limit)),
    ] {
        assert_eq!(failed_watch(end, deadline, stop_at, "boom".to_owned(), seen), expected, "{name}");
    }
}
