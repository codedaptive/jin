// codechi:test zut
use crate::{Ending, RunError};
use cjin_rows::Reason;

#[test]
fn unknown_has_unclear_reason() {
    assert_eq!(RunError::unknown("pytest:test_a"), RunError::from(Ending::Unknown {
        message: "unknown test pytest:test_a".into(),
        reason: Reason::Unclear,
    }));
}
