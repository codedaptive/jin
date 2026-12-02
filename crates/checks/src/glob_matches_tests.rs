use crate::glob_matches::glob_matches;

#[test]
fn matches_the_whole_text_without_crossing_folders() {
    let cases = [
        ("*.rs", "a.rs", true),
        ("*.rs", "src/a.rs", false),
        ("src/*", "src/a", true),
        ("src/*", "src/a/b", false),
        ("a?c", "abc", true),
        ("a?c", "a/c", false),
        ("a?c", "abbc", false),
        ("src/a.rs", "src/a.rs", true),
        ("src", "src/a", false),
        ("*", "", true),
        ("?", "", false),
    ];
    for (pattern, text, expected) in cases {
        assert_eq!(glob_matches(pattern, text), expected, "pattern {pattern:?}, text {text:?}");
    }
}
