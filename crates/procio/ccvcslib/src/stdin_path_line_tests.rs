use crate::stdin_path_line::stdin_path_line;

#[test]
fn zut_stdin_path_line_frames_plain_path() {
    assert_eq!(stdin_path_line(b"a.ts"), b"\"a.ts\"\n");
}

#[test]
fn zut_stdin_path_line_escapes_quote_and_backslash() {
    assert_eq!(stdin_path_line(b"x\"y\\z"), b"\"x\\\"y\\\\z\"\n");
}

#[test]
fn zut_stdin_path_line_escapes_line_feed() {
    assert_eq!(stdin_path_line(b"a\nb"), b"\"a\\012b\"\n");
}

#[test]
fn zut_stdin_path_line_escapes_carriage_return() {
    assert_eq!(stdin_path_line(b"a\rb"), b"\"a\\015b\"\n");
}

#[test]
fn zut_stdin_path_line_escapes_tab() {
    assert_eq!(stdin_path_line(b"a\tb"), b"\"a\\011b\"\n");
}

#[test]
fn zut_stdin_path_line_escapes_low_control_byte() {
    assert_eq!(stdin_path_line(b"a\x01b"), b"\"a\\001b\"\n");
}

#[test]
fn zut_stdin_path_line_escapes_delete_byte() {
    assert_eq!(stdin_path_line(b"a\x7fb"), b"\"a\\177b\"\n");
}

#[test]
fn zut_stdin_path_line_preserves_utf8_bytes() {
    assert_eq!(stdin_path_line(b"\xc3\xa9"), b"\"\xc3\xa9\"\n");
}

#[test]
fn zut_stdin_path_line_frames_empty_path() {
    assert_eq!(stdin_path_line(b""), b"\"\"\n");
}
