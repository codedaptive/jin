use super::*;

#[test]
fn origins() {
    for (base, from, empty, token) in [
        (Some("def"), Some("abc"), true, "commit abc"),
        (Some("def"), None, true, "base def"),
        (Some("def"), None, false, "own earlier build"),
        (None, None, true, "no base was given"),
        (None, None, false, "no base was given"),
    ] {
        assert!(started_line("sample", base, from, empty).contains(token));
    }
}
