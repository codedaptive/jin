use crate::is_cover_glob::is_cover_glob;

#[test]
fn identifies_cover_globs() {
    let cases = [
        ("src/*.rs", true),
        ("a?c", true),
        ("src", false),
        (".", false),
        ("", false),
    ];
    for (item, expected) in cases {
        assert_eq!(is_cover_glob(item), expected, "item {item:?}");
    }
}
