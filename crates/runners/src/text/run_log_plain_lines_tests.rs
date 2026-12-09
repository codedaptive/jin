use super::RunLog;

#[test]
fn plain_lines_are_the_lines_without_colour() {
    // (case, log, its lines without colour)
    let rows: [(&str, &str, &[&str]); 15] = [
        ("empty", "", &[]),
        ("colour and reset", "test a ... \x1b[32mok\x1b[0m\nnext\n", &["test a ... ok", "next"]),
        ("a phrase split by colour", "No space \x1b[1mleft\x1b[0m on device", &["No space left on device"]),
        ("crlf after a reset", "\x1b[1mFinished\x1b[0m\r\nb", &["Finished", "b"]),
        ("a cr hidden behind a reset", "a\r\x1b[0m\nb\n", &["a", "b"]),
        ("colour on both sides of a crlf", "a\x1b[1m\r\x1b[0m\n\x1b[2Kb\r\n", &["a", "b"]),
        ("an os command", "\x1b]0;title\x07run\n", &["run"]),
        ("an os command across a newline joins its lines", "a\x1b]0;t\nb\x07c\n", &["ac"]),
        ("an os command across a crlf", "a\x1b]0;t\r\nb\x07c\r\nd", &["ac", "d"]),
        ("an os command never ended swallows the rest", "a\x1b]x\nb\nc", &["a"]),
        ("an os command ended by ESC backslash", "a\x1b]8;;x\ny\x1b\\b\nc\n", &["ab", "c"]),
        ("an ESC inside an os command, then a newline", "a\x1b]x\x1b\nb\x07c\n", &["ac"]),
        ("an ESC at a line's end starts no sequence", "a\x1b\nb\n", &["a\x1b", "b"]),
        ("an ESC at the log's end is kept", "a\n\x1b", &["a", "\x1b"]),
        ("a control sequence does not cross a newline", "a\x1b[1\nb\n", &["a", "b"]),
    ];
    for (case, text, want) in rows {
        assert_eq!(RunLog::text(text).plain_lines().collect::<Vec<_>>(), want, "{case}");
    }
}
