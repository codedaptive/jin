use super::strip_colour;

#[test]
fn removes_a_colour_and_its_reset() {
    assert_eq!(strip_colour("test a ... \x1b[32mok\x1b[0m"), "test a ... ok");
}

#[test]
fn removes_private_parameter_bytes() {
    assert_eq!(strip_colour("\x1b[>4;2mrunning 3 tests"), "running 3 tests");
}

#[test]
fn removes_colon_separated_parameters() {
    assert_eq!(strip_colour("\x1b[38:5:1mFAILED\x1b[m"), "FAILED");
}

#[test]
fn removes_intermediate_bytes() {
    assert_eq!(strip_colour("a\x1b[1 qb"), "ab");
}

#[test]
fn removes_cursor_moves_and_line_clears() {
    assert_eq!(strip_colour("\x1b[2K\x1b[1A   Compiling"), "   Compiling");
}

#[test]
fn leaves_plain_text_unchanged() {
    let plain = "test result: ok. 3 passed; 0 failed; [1] ignored ]";
    assert_eq!(strip_colour(plain), plain);
}

#[test]
fn keeps_a_lone_escape_at_the_end() {
    assert_eq!(strip_colour("done\x1b"), "done\x1b");
}

#[test]
fn keeps_an_escape_that_starts_no_sequence() {
    assert_eq!(strip_colour("a\x1bxb"), "a\x1bxb");
}

#[test]
fn removes_an_os_command_ended_by_bel() {
    assert_eq!(strip_colour("\x1b]0;cargo test\x07running"), "running");
}

#[test]
fn removes_an_os_command_ended_by_string_terminator() {
    let link = "\x1b]8;;https://example.invalid\x1b\\src/lib.rs\x1b]8;;\x1b\\:4";
    assert_eq!(strip_colour(link), "src/lib.rs:4");
}

#[test]
fn a_cut_short_sequence_keeps_the_byte_that_broke_it() {
    assert_eq!(strip_colour("\x1b[31\u{e9}t\u{e9}"), "\u{e9}t\u{e9}");
}

#[test]
fn keeps_text_that_is_not_ascii() {
    assert_eq!(strip_colour("\x1b[1m\u{2713} pass\x1b[0m \u{65e5}"), "\u{2713} pass \u{65e5}");
}
