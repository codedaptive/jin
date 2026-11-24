//! Expected values are the fork's gitTopLevel (4fdda779 src/extensions/host/fresh/checkpoint.ts:170-175) on the
//! same stdout, written out by hand; the lossy case is node's `Buffer.toString('utf8')` output.

use crate::top_level_line::top_level_line;

#[test]
fn a_top_level_ending_in_a_space_keeps_the_space() {
    assert_eq!(top_level_line(b"/x/repo \n"), "/x/repo ");
}

#[test]
fn a_leading_space_is_kept() {
    assert_eq!(top_level_line(b" /x/repo\n"), " /x/repo");
}

#[test]
fn only_one_trailing_line_feed_is_dropped() {
    assert_eq!(top_level_line(b"/x/repo\n\n"), "/x/repo\n");
}

#[test]
fn a_line_without_a_line_feed_is_unchanged() {
    assert_eq!(top_level_line(b"/x/repo"), "/x/repo");
}

#[test]
fn an_empty_answer_is_empty() {
    assert_eq!(top_level_line(b""), "");
}

#[cfg(unix)]
#[test]
fn on_unix_a_carriage_return_before_the_line_feed_is_part_of_the_name() {
    assert_eq!(top_level_line(b"/x/r\r\n"), "/x/r\r");
}

#[cfg(windows)]
#[test]
fn on_windows_a_carriage_return_before_the_line_feed_is_line_end() {
    assert_eq!(top_level_line(b"C:/x/r\r\n"), "C:/x/r");
}

#[cfg(unix)]
#[test]
fn on_unix_a_carriage_return_without_a_line_feed_is_kept() {
    assert_eq!(top_level_line(b"/x/r\r"), "/x/r\r");
}

#[cfg(windows)]
#[test]
fn zut_on_windows_a_carriage_return_without_a_line_feed_is_line_end() {
    assert_eq!(top_level_line(b"/x/r\r"), "/x/r");
}

#[test]
fn a_byte_that_is_not_utf8_becomes_the_replacement_character() {
    // node: Buffer.from([0x2f,0x78,0x2f,0x63,0x61,0x66,0xe9,0x0a]).toString('utf8') less its LF is "/x/caf\uFFFD".
    assert_eq!(top_level_line(b"/x/caf\xe9\n"), "/x/caf\u{FFFD}");
}
