use super::log_unreadable;

#[test]
fn unreadable_log_names_the_receipt_and_the_read_error() {
    assert_eq!(
        log_unreadable("abc123", &std::io::Error::other("input error")),
        "the log of receipt abc123 cannot be read: input error"
    );
}
