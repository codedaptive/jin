// codechi:test zut
use cjin_runner::{bound_invocation, build_limit};
use std::time::{Duration, Instant};

#[test]
fn build_limit_chooses_the_earlier_listing_or_invocation_end() {
    bound_invocation(Instant::now() + Duration::from_secs(300));
    for (label, end, expected, bounded) in [
        ("invocation", None, 300, true),
        ("listing", Some(Instant::now() + Duration::from_secs(30)), 30, false),
        ("invocation after listing", Some(Instant::now() + Duration::from_secs(600)), 300, true),
    ] {
        let (limit, actual_bounded) = build_limit(end);
        assert_eq!(actual_bounded, bounded, "{label}");
        let expected = Duration::from_secs(expected);
        assert!(
            limit >= expected.saturating_sub(Duration::from_secs(2)) && limit <= expected + Duration::from_secs(2),
            "{label}: {limit:?} was not near {expected:?}"
        );
    }
}
