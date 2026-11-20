use crate::split_command::split_command;
use crate::value_error::ValueError;

fn words(s: &str) -> Vec<String> {
    split_command(s, 0).unwrap()
}

fn list(ws: &[&str]) -> Vec<String> {
    ws.iter().map(|w| w.to_string()).collect()
}

fn needs_shell(c: &str, at: usize) -> ValueError {
    ValueError {
        at,
        what: format!("the command uses `{c}`, which needs a shell"),
        fix: "use sh -c '...'".to_string(),
    }
}

fn unclosed(at: usize) -> ValueError {
    ValueError { at, what: "a quote is not closed".to_string(), fix: "close the quote".to_string() }
}

#[test]
fn whitespace_separates_words() {
    assert_eq!(words("cargo test -p store"), list(&["cargo", "test", "-p", "store"]));
    assert_eq!(words("  pytest\t search/tests \n"), list(&["pytest", "search/tests"]));
}

#[test]
fn single_quotes_keep_everything_literal() {
    assert_eq!(words("sh -c 'a | b && $X *'"), list(&["sh", "-c", "a | b && $X *"]));
    assert_eq!(words(r"echo 'a\b'"), list(&["echo", r"a\b"]));
}

#[test]
fn double_quotes_keep_words_together_and_take_their_escapes() {
    assert_eq!(words(r#"echo "a b""#), list(&["echo", "a b"]));
    assert_eq!(words(r#"echo "q\" s\\ d\$ t\`""#), list(&["echo", r#"q" s\ d$ t`"#]));
}

#[test]
fn a_backslash_before_another_character_in_double_quotes_stays() {
    assert_eq!(words(r#"echo "a\nb""#), list(&["echo", r"a\nb"]));
}

#[test]
fn shell_characters_inside_double_quotes_other_than_dollar_and_backtick_are_literal() {
    assert_eq!(words(r#"grep "a|b*c?[d]""#), list(&["grep", "a|b*c?[d]"]));
}

#[test]
fn a_backslash_outside_quotes_makes_the_next_character_literal() {
    assert_eq!(words(r"echo a\ b \$x \*"), list(&["echo", "a b", "$x", "*"]));
}

#[test]
fn a_trailing_backslash_stays_as_written() {
    assert_eq!(words(r"echo a\"), list(&["echo", r"a\"]));
}

#[test]
fn an_empty_pair_of_quotes_is_an_empty_word() {
    assert_eq!(words(r#"prog "" ''"#), list(&["prog", "", ""]));
}

#[test]
fn quoted_and_unquoted_parts_join_into_one_word() {
    assert_eq!(words(r#"a'b c'"d e"f"#), list(&["ab cd ef"]));
}

#[test]
fn tilde_and_hash_inside_a_word_are_literal() {
    assert_eq!(words("prog a~b c#d"), list(&["prog", "a~b", "c#d"]));
}

#[test]
fn each_unquoted_shell_character_is_an_error_at_its_position() {
    for c in ["$", "`", "*", "?", "[", "|", "&", ";", "<", ">", "(", ")"] {
        // In `prog x a<c>` the character is at byte 8 of the string, which starts at byte 10: 18 in the file.
        let s = format!("prog x a{c}");
        assert_eq!(split_command(&s, 10), Err(needs_shell(c, 18)), "for {c}");
    }
}

#[test]
fn a_tilde_or_hash_that_starts_a_word_is_an_error() {
    assert_eq!(split_command("ls ~/x", 0), Err(needs_shell("~", 3)));
    assert_eq!(split_command("prog #note", 4), Err(needs_shell("#", 9)));
}

#[test]
fn dollar_or_backtick_inside_double_quotes_is_an_error_at_it() {
    assert_eq!(split_command(r#"echo "a $HOME""#, 100), Err(needs_shell("$", 108)));
    assert_eq!(split_command(r#"echo "`date`""#, 0), Err(needs_shell("`", 6)));
}

#[test]
fn the_error_column_counts_bytes_of_wide_characters() {
    // `é` is two bytes, so `|` is at byte 7.
    assert_eq!(split_command("echo é|x", 0), Err(needs_shell("|", 7)));
}

#[test]
fn an_unclosed_quote_is_an_error_at_the_opening_quote() {
    assert_eq!(split_command("echo 'abc", 20), Err(unclosed(25)));
    assert_eq!(split_command(r#"echo x "abc"#, 0), Err(unclosed(7)));
    assert_eq!(split_command(r#"echo "abc\"#, 0), Err(unclosed(5)));
}

#[test]
fn an_empty_or_blank_command_is_an_error_at_its_start() {
    let empty =
        ValueError { at: 12, what: "the command is empty".to_string(), fix: "name the program to run".to_string() };
    assert_eq!(split_command("", 12), Err(empty.clone()));
    assert_eq!(split_command("   \t", 12), Err(empty));
}
