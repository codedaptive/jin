use super::TestTimesError;

#[test]
fn test_times_errors_keep_their_message_and_have_no_source() {
    for (variant, expected) in [
        (
            TestTimesError::NotSettled,
            "the top jin.toml has a problem, so where receipts are kept is not settled: nothing is written",
        ),
        (TestTimesError::NotAReceiptId("bad-id".into()), "bad-id is not a receipt id"),
        (TestTimesError::Io("disk full".into()), "cannot write test times: disk full"),
    ] {
        let error: &dyn std::error::Error = &variant;
        assert!(error.source().is_none(), "{error:?}");
        assert_eq!(error.to_string(), expected);
    }
}
