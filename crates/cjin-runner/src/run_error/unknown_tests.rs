// codechi:test zut
use crate::RunError;

#[test]
fn unknown_returns_pending_without_reads() {
    assert_eq!(RunError::unknown("pytest:test_a"), RunError::Pending {
        message: "unknown test pytest:test_a".into(),
        fault: None,
        tracer_fault: false,
        tree_changed: false,
        retry_on_change: None,
        reads: vec![],
    });
}
