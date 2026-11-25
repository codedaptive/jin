use crate::VcsFailure;

#[test]
fn unit_v1_from_string_keeps_the_message_with_no_exit_status() {
    assert_eq!(
        VcsFailure::from(String::from("empty answer")),
        VcsFailure { message: "empty answer".to_string(), exit_status: None }
    );
}
