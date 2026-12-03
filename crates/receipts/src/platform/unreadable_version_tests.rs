use super::UNREADABLE_VERSION;

#[test]
fn unreadable_version_is_the_token_the_spec_names() {
    assert_eq!(UNREADABLE_VERSION, "(unreadable)");
}
