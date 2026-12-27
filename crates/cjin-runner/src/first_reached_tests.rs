// codechi:test zut
use super::first_reached;
use procio::StopCause;
use std::time::{Duration, Instant};

#[test]
fn first_reached_orders_limits_and_stops() {
    let seen = Instant::now();
    let one = seen - Duration::from_secs(1);
    let two = seen - Duration::from_secs(2);
    let future = seen + Duration::from_secs(1);
    for (name, own_end, bound, stop_at, expected) in [
        ("nothing set", None, None, None, (None, false)),
        ("own end passed", Some(one), None, None, (Some(StopCause::OverLimit), false)),
        ("bound passed", None, Some(one), None, (Some(StopCause::Bound), false)),
        ("both limits future", Some(future), Some(future), None, (None, false)),
        ("bound first", Some(one), Some(two), None, (Some(StopCause::Bound), false)),
        ("own end first", Some(two), Some(one), None, (Some(StopCause::OverLimit), false)),
        ("limits tied", Some(one), Some(one), None, (Some(StopCause::OverLimit), false)),
        ("stop without passed limit", Some(future), None, Some(one), (None, true)),
        ("stop after seen", None, None, Some(future), (None, false)),
        ("stop before own end", Some(one), None, Some(two), (None, true)),
        ("stop at own end", Some(one), None, Some(one), (Some(StopCause::OverLimit), false)),
        ("stop after own end", Some(two), None, Some(one), (Some(StopCause::OverLimit), false)),
        ("stop after bound", None, Some(two), Some(one), (Some(StopCause::Bound), false)),
    ] {
        assert_eq!(first_reached(own_end, bound, stop_at, seen), expected, "{name}");
    }
}
