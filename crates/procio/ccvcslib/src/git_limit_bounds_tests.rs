use super::git_limit::GitLimit;
use super::git_limit_bounds::git_limit_bounds;
use std::time::Duration;

#[test]
fn a_bounded_call_stalls_at_ten_seconds_and_caps_at_sixty_and_an_unlimited_one_has_no_bounds() {
    let rows = [
        (GitLimit::Bounded, Some((Duration::from_secs(10), Duration::from_secs(60)))),
        (GitLimit::Unlimited, None),
    ];
    for (limit, expected) in rows {
        assert_eq!(git_limit_bounds(limit), expected, "{limit:?}");
    }
}
