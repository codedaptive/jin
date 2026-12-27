// codechi:test zut
use super::wait_error_at;
use crate::WaitEnd;
use std::time::{Duration, Instant};

#[test]
fn wait_error_at_lets_a_stop_or_a_reached_bound_decide() {
    let seen = Instant::now();
    let one = seen - Duration::from_secs(1);
    let two = seen - Duration::from_secs(2);
    for (name, bound, stop_at, expected) in [
        ("no bound", None, None, Err("boom".to_owned())),
        ("bound after seen", Some(seen + Duration::from_secs(1)), None, Err("boom".to_owned())),
        ("bound at seen", Some(seen), None, Ok((WaitEnd::Deadline, true))),
        ("bound before seen", Some(one), None, Ok((WaitEnd::Deadline, true))),
        ("a stop requested", None, Some(one), Ok((WaitEnd::Stopped, false))),
        ("a stop before the bound", Some(one), Some(two), Ok((WaitEnd::Stopped, false))),
        ("a stop after the bound", Some(two), Some(one), Ok((WaitEnd::Deadline, true))),
    ] {
        assert_eq!(wait_error_at("boom".to_owned(), bound, stop_at, seen), expected, "{name}");
    }
}
