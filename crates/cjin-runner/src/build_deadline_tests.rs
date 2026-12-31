// codechi:test zut
use super::build_deadline;
use std::time::Duration;

#[test]
fn default_build_deadline_is_six_minutes() {
    assert_eq!(build_deadline(), Duration::from_secs(360));
}
