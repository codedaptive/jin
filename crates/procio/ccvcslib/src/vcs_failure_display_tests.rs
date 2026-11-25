use crate::VcsFailure;

#[test]
fn unit_v1_displays_only_the_message() {
    let failure = VcsFailure { message: "fatal: bad object".to_string(), exit_status: Some(128) };
    assert_eq!(failure.to_string(), "fatal: bad object");
}
