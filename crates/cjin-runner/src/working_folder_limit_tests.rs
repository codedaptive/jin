#[test]
fn default_working_folder_limit_is_eight() {
    assert_eq!(super::working_folder_limit(), 8);
}
