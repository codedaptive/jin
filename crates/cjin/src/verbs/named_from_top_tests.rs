// codechi:test zut
#[test]
fn a_top_that_cannot_be_resolved_names_the_file_from_the_raw_top() {
    let named = super::named_from_top::named_from_top(
        std::path::Path::new("repo"),
        None,
        std::path::Path::new("repo/crates/store"),
        None,
        "crates/./gone/../store/receipts.rs",
    );
    assert_eq!(named.as_deref(), Some("crates/store/crates/store/receipts.rs"));
}
