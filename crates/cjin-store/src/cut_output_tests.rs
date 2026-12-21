use crate::cut_output;
use std::borrow::Cow;

#[test]
fn cut_output_keeps_both_ends_by_character() {
    for (head, middle, tail, marker) in [
        ("a", String::new(), "b", ""),
        ("a", "x".into(), "b", "\n[jin: 1 characters cut]\n"),
        ("é", "é".repeat(4_464), "é", "\n[jin: 4464 characters cut]\n"),
        ("a", "\n1 skipped in 1s\n".into(), "b", "\n[jin: 17 characters cut]\n"),
    ] {
        let head = head.repeat(32_768);
        let tail = tail.repeat(32_768);
        let input = format!("{head}{middle}{tail}");
        let result = cut_output(&input);
        assert_eq!(matches!(result, Cow::Borrowed(_)), marker.is_empty(), "{marker:?}");
        assert_eq!(result, format!("{head}{marker}{tail}"));
    }
}
