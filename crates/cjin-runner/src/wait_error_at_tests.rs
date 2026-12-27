// codechi:test zut
use super::wait_error_at;
use crate::WaitEnd;
use std::time::{Duration, Instant};

#[test]
fn wait_error_at_lets_a_reached_bound_decide() {
    let seen = Instant::now();
    for (name, bound, expected) in [
        ("no bound", None, Err("boom".to_owned())),
        ("bound after seen", Some(seen + Duration::from_secs(1)), Err("boom".to_owned())),
        ("bound at seen", Some(seen), Ok((WaitEnd::Deadline, true))),
        ("bound before seen", Some(seen - Duration::from_secs(1)), Ok((WaitEnd::Deadline, true))),
    ] {
        assert_eq!(wait_error_at("boom".to_owned(), bound, seen), expected, "{name}");
    }
}
