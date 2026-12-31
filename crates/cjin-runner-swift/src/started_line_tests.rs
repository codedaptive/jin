use super::*;

#[test]
fn origins() {
    for (base, from, token) in [
        (Some("def"), Some("abc"), "commit abc"),
        (Some("def"), None, "base def"),
        (None, None, "no base was given"),
    ] {
        assert!(started_line("sample", base, from).contains(token));
    }
}
