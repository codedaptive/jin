// codechi:test zut
use crate::{Reason, RunError};

#[test]
fn unknown_has_unclear_reason() {
    assert_eq!(RunError::unknown("pytest:test_a"), RunError::Unknown {
        message: "unknown test pytest:test_a".into(),
        reason: Reason::Unclear,
    });
}
