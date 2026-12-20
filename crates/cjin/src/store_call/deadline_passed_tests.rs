// codechi:test zut
use super::StoreCall;
use std::time::Duration;

fn deadline_passed(limit: Option<Duration>, expected: bool) {
    let call = StoreCall::saying(crate::store_call::CallKind::TestsFor, |_| {});
    let call = match limit {
        Some(limit) => call.with_deadline(limit),
        None => call,
    };
    assert_eq!(call.deadline_passed(), expected);
}

macro_rules! cases {
    ($($name:ident: ($limit:expr, $expected:expr)),+ $(,)?) => {$ (
        #[test]
        fn $name() { deadline_passed($limit, $expected); }
    )+};
}

cases! {
    fresh: (None, false),
    zero: (Some(Duration::ZERO), true),
    sixty_seconds: (Some(Duration::from_secs(60)), false),
}
