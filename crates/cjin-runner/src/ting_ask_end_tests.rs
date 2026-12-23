use crate::ting_ask_end::ask_end;
use std::time::{Duration, Instant};

#[test]
fn ask_end_answers() {
    let now = Instant::now();
    for (bound, expected) in [
        (Some(now + Duration::from_secs(7)), now + Duration::from_secs(7)),
        (Some(now + Duration::from_secs(900)), now + Duration::from_secs(900)),
        (None, now + Duration::from_secs(300)),
    ] {
        assert_eq!(ask_end(bound, now), expected, "bound: {bound:?}");
    }
}
