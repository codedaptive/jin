use super::MESSAGE_LIMIT;

#[test]
fn a_message_keeps_two_thousand_characters() {
    assert_eq!(MESSAGE_LIMIT, 2000);
}
