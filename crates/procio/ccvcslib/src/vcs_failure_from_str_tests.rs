use crate::VcsFailure;

#[test]
fn unit_v1_from_str_keeps_the_message_with_no_exit_status() {
    assert_eq!(
        VcsFailure::from("not a revision id"),
        VcsFailure { message: "not a revision id".to_string(), exit_status: None }
    );
}
