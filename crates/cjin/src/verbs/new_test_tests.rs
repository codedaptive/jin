// codechi:test zut
#[test]
fn an_absolute_path_is_normalised_past_current_and_parent_folders() {
    let path = std::path::Path::new("/repo").join("crates/./gone/../store/receipts.rs");
    assert_eq!(super::new_test::normal(&path), std::path::Path::new("/repo/crates/store/receipts.rs"));
}
