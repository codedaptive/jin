use crate::unreadable_name;

#[test]
fn unreadable_name_recognizes_names_outside_the_written_form() {
    let mut failures = Vec::new();
    for (name, expected) in [
        ("/outside/lib.rs", false),
        (".", false),
        ("", false),
        ("/outside/caf\u{e9}.rs", false),
        ("a\\\\b", false),
        ("/outside/\\xff.rs", true),
        ("\\xff\\xfe", true),
        ("\\x80", true),
        ("a\\xffb", true),
        ("/outside/lib\u{FFFD}.rs", true),
        ("\\x41", true),
        ("\\xFF", true),
        ("a\\b", true),
        ("a\\", true),
        ("\\xf", true),
        ("\\xzz", true),
        ("\\xc3\\xa9", true),
        ("\\xc3a", true),
    ] {
        let actual = unreadable_name(name);
        if actual != expected {
            failures.push((name, actual, expected));
        }
    }
    assert!(failures.is_empty(), "{failures:?}");
}
