#[test]
fn an_absolute_path_is_normalised_past_current_and_parent_folders() {
    let path = std::path::Path::new("/repo").join("crates/./gone/../store/receipts.rs");
    assert_eq!(super::normal(&path), std::path::Path::new("/repo/crates/store/receipts.rs"));
}

#[cfg(windows)]
#[test]
fn a_verbatim_input_under_a_top_that_does_not_exist_is_named_from_the_top() {
    let top = std::path::Path::new(r"C:\cjin-no-such-top\repo");
    let cwd = std::path::Path::new(r"C:\cjin-no-such-cwd");
    let path = r"\\?\C:\cjin-no-such-top\repo\crates\.\gone\..\store\receipts.rs";
    assert_eq!(super::relative(top, cwd, path).as_deref(), Some("crates/store/receipts.rs"));
}
