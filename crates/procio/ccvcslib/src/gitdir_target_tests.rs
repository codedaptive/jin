use crate::gitdir_target::gitdir_target;

macro_rules! target_case {
    ($name:ident, $text:expr, $expected:expr) => {
        #[test]
        fn $name() {
            assert_eq!(gitdir_target($text), $expected);
        }
    };
}

target_case!(absolute_target, "gitdir: /r/.git/worktrees/a\n", Some("/r/.git/worktrees/a"));
target_case!(later_line_and_trimmed_target, "x\ngitdir:../m  \n", Some("../m"));
target_case!(blank_target, "gitdir:   \n", None);
target_case!(missing_line, "nothing", None);
target_case!(leading_space_does_not_match, " gitdir: x", None);
target_case!(first_matching_line_wins, "gitdir: first\ngitdir: second\n", Some("first"));
target_case!(whitespace_crosses_newline, "gitdir:\n  ../m\n", Some("../m"));
target_case!(blank_line_consumes_next_gitdir_line, "gitdir:   \ngitdir: later\n", Some("gitdir: later"));
target_case!(only_whitespace_to_end, "gitdir:\n\n \n", None);
target_case!(crlf_ends_target, "gitdir: x\r\n", Some("x"));
target_case!(line_can_start_after_cr, "a\rgitdir: y", Some("y"));
target_case!(cr_ends_target, "gitdir: a\rb", Some("a"));
target_case!(bom_is_whitespace, "gitdir:\u{feff}x", Some("x"));
target_case!(nel_is_not_whitespace, "gitdir: \u{85}x", Some("\u{85}x"));
target_case!(line_can_start_after_line_separator, "a\u{2028}gitdir: y", Some("y"));
target_case!(line_can_start_after_paragraph_separator, "a\u{2029}gitdir: y", Some("y"));
target_case!(line_separator_ends_target, "gitdir: a\u{2028}b", Some("a"));
target_case!(paragraph_separator_ends_target, "gitdir: a\u{2029}b", Some("a"));
target_case!(nel_is_not_trimmed_at_end, "gitdir: x\u{85}", Some("x\u{85}"));

#[test]
fn all_javascript_whitespace_is_skipped_and_trimmed() {
    for whitespace in [
        '\t', '\n', '\u{000b}', '\u{000c}', '\r', ' ', '\u{00a0}', '\u{1680}',
        '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}',
        '\u{2006}', '\u{2007}', '\u{2008}', '\u{2009}', '\u{200a}', '\u{2028}',
        '\u{2029}', '\u{202f}', '\u{205f}', '\u{3000}', '\u{feff}',
    ] {
        let text = format!("gitdir:{whitespace}x{whitespace}");
        assert_eq!(gitdir_target(&text), Some("x"), "whitespace U+{:04X}", u32::from(whitespace));
    }
}
