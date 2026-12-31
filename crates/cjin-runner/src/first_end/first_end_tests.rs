// codechi:test zut
use crate::first_end;
use crate::StopKind::{Bound, Refused};
use std::time::{Duration, Instant};

#[test]
fn first_end_names_the_end_that_came_first() {
    let base = Instant::now();
    let at = |second| base + Duration::from_secs(second);
    for (label, deadline, told, now, expected) in [
        ("bound passed before a later told stop", Some(1), Some(2), 3, Some(Bound)),
        ("told strictly first, bound passed since", Some(2), Some(1), 3, Some(Refused)),
        ("told, bound ahead", Some(9), Some(1), 3, Some(Refused)),
        ("told, no bound", None, Some(1), 3, Some(Refused)),
        ("same instant", Some(2), Some(2), 3, Some(Bound)),
        ("no stop, bound passed", Some(1), None, 3, Some(Bound)),
        ("no stop, bound at this moment", Some(3), None, 3, Some(Bound)),
        ("no stop, deadline ahead", Some(9), None, 3, None),
        ("no stop, no bound", None, None, 3, None),
    ] {
        assert_eq!(first_end(deadline.map(at), told.map(at), at(now)), expected, "{label}");
    }
}
