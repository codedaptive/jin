// codechi:test zut
use crate::is_ting_wait_line::is_ting_wait_line;

#[test]
fn only_the_whole_wait_line_is_one() {
    for (text, expected) in [
        ("the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said index.state indexing.", true),
        ("the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said no state.", true),
        ("ting:the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said index.state indexing.", true),
        ("the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped.", false),
        ("the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said index.state indexing.\nthe bound passed; roots not listed: py:b.", false),
        ("1:the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said index.state indexing.", false),
        ("", false),
        ("the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said index.state indexing", false),
    ] {
        assert_eq!(is_ting_wait_line(text), expected, "{text}");
    }
}
