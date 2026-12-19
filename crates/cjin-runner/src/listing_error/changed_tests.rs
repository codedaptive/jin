// codechi:test zut
use crate::ListingError;

#[test]
fn changed_is_pending_without_tests_or_tracer_fault() {
    let error = ListingError::changed("sample/test.py".into());
    match error {
        ListingError::Pending { message, tracer_fault, tests } => {
            assert_eq!(message, "sample/test.py");
            assert!(!tracer_fault);
            assert!(tests.is_empty());
        }
        other => panic!("expected Pending, got {other:?}"),
    }
}
