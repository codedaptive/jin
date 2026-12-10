use super::word::word;

#[test]
fn word_is_true_only_for_a_non_empty_space_free_part() {
    let rows: [(&str, bool); 4] = [("example.com/dep", true), ("v1.2.0", true), ("", false), ("a b", false)];
    for (part, expected) in rows {
        assert_eq!(word(part), expected, "part {part:?}");
    }
}
