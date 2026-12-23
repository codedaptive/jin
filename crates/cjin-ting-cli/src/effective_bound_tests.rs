// codechi:test zut
use crate::effective_bound::effective_bound;
use std::time::{Duration, Instant};

#[test]
fn effective_bound_answers() {
    let now = Instant::now() + Duration::from_secs(1);
    let bound = Duration::from_secs(5);
    for (end, expected) in [
        (None, now + Duration::from_secs(5)),
        (Some(now + Duration::from_secs(2)), now + Duration::from_secs(2)),
        (Some(now + Duration::from_secs(8)), now + Duration::from_secs(5)),
        (Some(now - Duration::from_secs(1)), now - Duration::from_secs(1)),
    ] {
        assert_eq!(effective_bound(end, now, bound), expected, "end: {end:?}");
    }
}
