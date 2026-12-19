// codechi:test zut
use super::in_force;
use std::time::Duration;

#[test]
fn default_test_and_build_limits() {
    assert_eq!(in_force(), (Duration::from_secs(30), Duration::from_secs(360)));
}
