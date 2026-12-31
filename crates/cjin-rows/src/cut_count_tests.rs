// codechi:test zut
use super::cut_count;

#[test]
fn reads_cut_marker_at_character_boundaries() {
    let marker = |left: &str, count: &str, right: &str| format!("{left}\n[jin: {count} characters cut]\n{right}");
    let head = "x".repeat(32_768);
    let tail = "t".repeat(32_768);
    let wide_head = "é".repeat(32_768);
    let wide_tail = "界".repeat(32_768);
    for (name, text, expected) in [
        ("at boundary", marker(&head, "5", &tail), Some(5)),
        ("multibyte", marker(&wide_head, "5", &wide_tail), Some(5)),
        ("multibyte tail one short", marker(&wide_head, "5", &"界".repeat(32_767)), None),
        ("late", marker(&"x".repeat(32_769), "5", &tail), None),
        ("no digits", marker(&head, "", &tail), None),
        ("no newline before", format!("{head}[jin: 5 characters cut]\n{tail}"), None),
        ("no newline after", format!("{head}\n[jin: 5 characters cut]{tail}"), None),
        ("short", "short".into(), None),
        ("all text", "a".repeat(200_000), None),
    ] {
        assert_eq!(cut_count(&text), expected, "{name}");
    }
    for (left, count, right, expected) in [
        (0, "1", 0, None),
        (32_767, "1", 32_769, None),
        (32_768, "1", 32_767, None),
        (32_768, "1", 32_769, None),
        (32_768, "2", 0, None),
        (32_768, "many", 32_768, None),
        (32_768, "0", 32_768, Some(0)),
        (32_768, "01", 32_768, None),
        (32_768, "+1", 32_768, None),
    ] {
        let text = marker(&"a".repeat(left), count, &"b".repeat(right));
        assert_eq!(cut_count(&text), expected, "head {left}, count {count}, tail {right}");
    }
    for (name, left, count, right, expected) in [
        ("zero", "a", 0, "b", Some(0)),
        ("one", "a", 1, "b", Some(1)),
        ("large", "a", 134_464, "b", Some(134_464)),
        ("multibyte round trip", "é", 5, "界", Some(5)),
    ] {
        let text = format!("{}{}{}", left.repeat(crate::CUT_SIDE), crate::cut_marker(count), right.repeat(crate::CUT_SIDE));
        assert_eq!(cut_count(&text), expected, "{name}");
    }
}
