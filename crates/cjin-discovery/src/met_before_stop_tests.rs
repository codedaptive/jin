// codechi:test zut
use crate::met_before_stop;
use std::time::{Duration, Instant};

fn check_met_before_stop(met: u64, stopped: Option<u64>, expected: bool) {
    let base = Instant::now();
    assert_eq!(
        met_before_stop(base + Duration::from_secs(met), stopped.map(|s| base + Duration::from_secs(s))),
        expected,
    );
}

macro_rules! cases {
    ($($name:ident: $met:expr, $stopped:expr, $expected:expr);+ $(;)?) => {
        $(#[test] fn $name() { check_met_before_stop($met, $stopped, $expected); })+
    };
}

cases! {
    no_stop: 1, None, true;
    before_stop: 0, Some(1), true;
    at_stop: 1, Some(1), false;
    after_stop: 2, Some(1), false;
}
