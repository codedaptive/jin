use crate::is_receipt_folder;

#[test]
fn only_the_two_top_receipt_folders_and_what_is_under_them_are_receipt_folders() {
    let rows = [
        ("validation/jin", true),
        (".jin", true),
        ("validation/jin/store-unit/r1.json", true),
        (".jin/cache", true),
        ("validation/jinx", false),
        (".jinx", false),
        ("crates/x/.jin", false),
        ("crates/x/validation/jin", false),
        ("jin.toml", false),
        ("validation/jin/", true),
        ("validation/jin.toml", false),
        ("validation/jin.json", false),
        ("sub/jin.toml", false),
        ("src/a.rs", false),
        ("", false),
    ];
    for (path, receipt) in rows {
        assert_eq!(is_receipt_folder(path), receipt, "{path}");
    }
}
