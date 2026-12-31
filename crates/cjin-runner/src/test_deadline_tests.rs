// codechi:test zut
use super::test_deadline;
use std::time::Duration;

#[test]
fn default_test_deadline_is_thirty_seconds() {
    assert_eq!(test_deadline(), Duration::from_secs(30));
}
