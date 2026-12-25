// codechi:test zut
use crate::is_ting_wait_line::is_ting_wait_line;

#[test]
fn only_the_whole_wait_line_is_one() {
    for (text, expected) in [
        ("the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped.", true),
        ("ting:the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped.", true),
        ("the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped.\nthe bound passed; roots not listed: py:b.", false),
        ("1:the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped.", false),
        ("the bound passed; roots not listed: py:b.", false),
        ("", false),
    ] {
        assert_eq!(is_ting_wait_line(text), expected, "{text}");
    }
}
