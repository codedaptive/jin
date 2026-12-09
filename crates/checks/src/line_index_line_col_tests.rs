use crate::line_index::LineIndex;

fn line_col(text: &str, byte: usize) -> (usize, usize) {
    LineIndex::new(text).line_col(byte)
}

#[test]
fn offset_zero_is_line_one_column_one() {
    assert_eq!(line_col("id = \"a\"\n", 0), (1, 1));
}

#[test]
fn counts_columns_within_the_first_line() {
    // `"` of the value sits at byte 5 of `id = "a"`.
    assert_eq!(line_col("id = \"a\"\n", 5), (1, 6));
}

#[test]
fn the_byte_after_a_newline_starts_the_next_line() {
    assert_eq!(line_col("[[check]]\nid = \"a\"\n", 10), (2, 1));
}

#[test]
fn counts_lines_and_columns_past_several_newlines() {
    let text = "[[check]]\nid = \"a\"\nrun = \"x\"\n";
    // `r` of `run` is byte 19, `"x"` starts at byte 25.
    assert_eq!(line_col(text, 19), (3, 1));
    assert_eq!(line_col(text, 25), (3, 7));
}

#[test]
fn the_newline_itself_is_the_last_column_of_its_line() {
    assert_eq!(line_col("ab\ncd", 2), (1, 3));
}

#[test]
fn counts_columns_in_characters_not_bytes() {
    // `é` is two bytes and `日` three, so `x` is at byte 10 but is the 8th character.
    assert_eq!(line_col("a = \"é日x\"", 10), (1, 8));
}

#[test]
fn an_offset_at_the_end_is_just_after_the_last_character() {
    assert_eq!(line_col("abc", 3), (1, 4));
    assert_eq!(line_col("ab\n", 3), (2, 1));
}

#[test]
fn an_offset_inside_a_character_is_just_after_it() {
    // `é` is bytes 0-1 of "é" and bytes 1-2 of "aé\nb".
    assert_eq!(line_col("é", 1), (1, 2));
    assert_eq!(line_col("aé\nb", 2), (1, 3));
}

#[test]
fn an_offset_beyond_the_end_is_just_after_the_last_character() {
    assert_eq!(line_col("abc", 10), (1, 4));
    assert_eq!(line_col("ab\nc", 9), (2, 2));
}
