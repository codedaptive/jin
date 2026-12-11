use std::path::Path;

#[test]
fn expired_deadline_does_not_count_as_a_filing_timeout() {
    assert!(!crate::moot::file_memory(
        Path::new("/nonexistent-ccjin-mootx01-test"),
        std::ffi::OsStr::new(""),
        &[],
        std::time::Instant::now() - std::time::Duration::from_secs(1),
    ));
}
