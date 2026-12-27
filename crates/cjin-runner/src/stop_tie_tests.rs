// codechi:test zut
use super::stop_tie;
use std::time::{Duration, Instant};

#[test]
fn stop_tie_lets_a_stop_win_at_the_own_limit_and_not_at_the_bound() {
    let end = Instant::now() + Duration::from_secs(1);
    let cases = [
        ("a git, judged or merged run's own limit: a stop at it wins", false, true),
        ("an end cut to the bound: a stop at it is after it", true, false),
    ];

    for (name, by_bound, expected) in cases {
        assert_eq!(stop_tie(by_bound)(end, end), expected, "{name}");
    }
}
