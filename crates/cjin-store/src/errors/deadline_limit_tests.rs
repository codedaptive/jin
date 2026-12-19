// codechi:test zut
use super::Deadline;
use std::time::Duration;

#[test]
fn limit_returns_the_configured_duration() {
    for limit in [Duration::from_secs(3), Duration::ZERO] {
        assert_eq!(Deadline::new(limit).limit(), limit);
    }
}
