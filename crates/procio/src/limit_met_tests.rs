// codechi:test zut
use std::time::{Duration, Instant};

use super::limit_met;
use crate::outcome::Outcome;

#[test]
fn only_a_run_over_its_own_limit_met_it_at_start_plus_the_limit() {
    let start = Instant::now();
    let end = start + Duration::from_secs(30);
    let limit = Duration::from_secs(7);
    for (label, outcome, limit, met) in [
        ("over its limit", Outcome::OverLimit, Some(limit), Some(start + limit)),
        ("over a limit it was not given", Outcome::OverLimit, None, None),
        ("exited", Outcome::Exited { code: 0 }, Some(limit), None),
        ("never launched", Outcome::NotLaunched, Some(limit), None),
    ] {
        assert_eq!(limit_met(&outcome, start, end, limit), (Duration::from_secs(30), met), "{label}");
    }
}
