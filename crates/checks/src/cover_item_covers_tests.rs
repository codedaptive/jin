use crate::cover_item_covers::cover_item_covers;

#[test]
fn glob_and_path_items_cover_paths_at_or_under_the_item() {
    let cases = [
        ("src", "src", true),
        ("src", "src/a.rs", true),
        ("src", "src2/a.rs", false),
        ("src", "sr", false),
        ("", "x/y", true),
        (".", "x/y", true),
        ("src/*.rs", "src/a.rs", true),
        ("src/*.rs", "src/sub/b.rs", false),
        ("src/*.rs", "README", false),
        ("crates/*/src", "crates/cli/src/main.rs", true),
        ("crates/*/src", "crates/cli/tests/a.rs", false),
        ("crates/*/src", "crates/src", false),
        ("s?c", "src/a", true),
    ];
    for (item, path, expected) in cases {
        assert_eq!(cover_item_covers(item, path), expected, "item {item:?}, path {path:?}");
    }
}
