use crate::VcsError;

#[test]
fn unit_a_failed_displays_its_message() {
    assert_eq!(VcsError::Failed("fatal: bad object".into()).to_string(), "fatal: bad object");
}

#[test]
fn unit_a_fixed_errors_display_on_one_nonempty_line() {
    for error in [VcsError::NotAWorkingCopy, VcsError::Unavailable] {
        let text = error.to_string();
        assert!(!text.is_empty());
        assert!(!text.contains('\n'));
        assert!(!text.contains('\r'));
    }
}
