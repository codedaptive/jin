// codechi:test zut
use super::cut_count;
use crate::output_cut;

#[test]
fn cut_count_reads_only_the_marker_output_cut_writes() {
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
    for (n, expected) in [
        (5, None),
        (65_536, None),
        (65_537, Some(1)),
        (70_000, Some(4_464)),
        (165_536, Some(100_000)),
        (200_000, Some(134_464)),
    ] {
        assert_eq!(cut_count(&output_cut(&"é".repeat(n))), expected, "é repeated {n}");
    }
    for (name, text, expected) in [
        ("short", "x".repeat(65_535), None),
        ("boundary", "x".repeat(65_536), None),
        ("cut", format!("{wide_head}abc{wide_tail}"), Some(3)),
    ] {
        assert_eq!(cut_count(&output_cut(&text)), expected, "{name}");
    }
}
