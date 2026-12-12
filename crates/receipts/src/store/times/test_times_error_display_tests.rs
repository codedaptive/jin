use super::TestTimesError;

#[test]
fn display_names_the_invalid_id() {
    assert!(TestTimesError::NotAReceiptId("../x".into()).to_string().contains("../x"));
}
