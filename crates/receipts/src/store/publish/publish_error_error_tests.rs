use super::PublishError;

#[test]
fn publish_errors_keep_their_message_and_have_no_source() {
    for (variant, expected) in [
        (PublishError::Io("disk full".into()), "cannot write the receipt: disk full"),
        (
            PublishError::ListMismatch { expected: "abcd".into(), got: "1234".into() },
            "the receipt names the test list abcd, but the names given hash to 1234",
        ),
        (
            PublishError::LogChanged { path: "check.log".into() },
            "the log check.log changed while it was kept: its length or hash is not the one the receipt was sealed with",
        ),
        (
            PublishError::NotSettled,
            "the top jin.toml has a problem, so where receipts are kept is not settled: nothing is written",
        ),
    ] {
        let error: &dyn std::error::Error = &variant;
        assert!(error.source().is_none(), "{error:?}");
        assert_eq!(error.to_string(), expected);
    }
}
