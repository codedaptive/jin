use crate::protected_folders::PROTECTED_FOLDERS;

#[test]
fn protected_folders_are_the_four_spec_s8_folders_in_order() {
    assert_eq!(PROTECTED_FOLDERS, ["/usr/bin", "/bin", "/sbin", "/System"]);
}
