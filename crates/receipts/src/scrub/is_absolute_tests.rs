use super::is_absolute;

#[test]
fn is_absolute_knows_a_slash_tilde_or_drive_path() {
    let cases = [
        ("slash and a name", "/a", true),
        ("a lone slash", "/", false),
        ("slash then a space", "/ x", false),
        ("slash then a stop", "/(", false),
        ("tilde slash", "~/x", true),
        ("tilde without slash", "~x", false),
        ("drive letter", "C:\\x", true),
        ("digit drive", "1:\\x", false),
        ("drive without backslash", "C:x", false),
        ("slash inside a word", "x/a", false),
        ("empty", "", false),
    ];
    for (name, rest, expected) in cases {
        assert_eq!(is_absolute(rest), expected, "{name}");
    }
}
