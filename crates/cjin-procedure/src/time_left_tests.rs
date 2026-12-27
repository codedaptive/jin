// codechi:test zut
use crate::time_left::time_left;
use std::time::{Duration, Instant};

macro_rules! time_left_rows {
    ($($name:ident: $deadline:expr, $now:literal, $expected:expr),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let b = Instant::now();
            assert_eq!(time_left($deadline.map(|seconds| b + Duration::from_secs(seconds)),
                b + Duration::from_secs($now)), $expected);
        })+
    };
}

time_left_rows! {
    no_deadline: None::<u64>, 0, None,
    future_deadline: Some(600), 0, Some(Duration::from_secs(600)),
    past_deadline: Some(0), 5, Some(Duration::ZERO),
}
