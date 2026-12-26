// codechi:test zut
use crate::earlier_of::earlier_of;
use std::time::{Duration, Instant};

fn check_earlier_of(case: u8) {
    let t0 = Instant::now();
    let t1 = t0 + Duration::from_secs(1);
    let t2 = t0 + Duration::from_secs(2);
    let (stop, bound, expected) = match case {
        0 => (Some(t1), Some(t2), Some(t1)),
        1 => (Some(t2), Some(t1), Some(t1)),
        2 => (Some(t1), None, Some(t1)),
        3 => (None, Some(t2), Some(t2)),
        4 => (None, None, None),
        _ => unreachable!(),
    };
    assert_eq!(earlier_of(stop, bound), expected);
}

macro_rules! cases {
    ($($name:ident: $case:expr),+ $(,)?) => {
        $(#[test] fn $name() { check_earlier_of($case); })+
    };
}

cases! {
    stop_before_bound: 0,
    bound_before_stop: 1,
    stop_only: 2,
    bound_only: 3,
    neither: 4,
}
