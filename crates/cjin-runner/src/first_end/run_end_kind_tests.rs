// codechi:test zut
use crate::run_end_kind;
use crate::StopKind::{Bound, Ended};
use std::time::{Duration, Instant};

#[test]
fn run_end_kind_names_the_end_that_came_first() {
    let base = Instant::now();
    let at = |second| base + Duration::from_secs(second);
    for (label, by_bound, deadline, told, expected) in [
        ("bound passed before a later told stop", true, Some(1), Some(2), Some(Bound)),
        ("told strictly first", true, Some(2), Some(1), Some(Ended)),
        ("same instant", true, Some(2), Some(2), Some(Bound)),
        ("told, bound passed first but did not limit the run", false, Some(1), Some(2), Some(Ended)),
        ("told, no bound", false, None, Some(1), Some(Ended)),
        ("no stop, ended by the bound", true, Some(1), None, Some(Bound)),
        ("no stop, deadline ahead", false, Some(9), None, None),
        ("no stop, no bound", false, None, None, None),
    ] {
        assert_eq!(run_end_kind(by_bound, deadline.map(at), told.map(at)), expected, "{label}");
    }
}
