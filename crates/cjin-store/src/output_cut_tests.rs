// codechi:test zut
use super::output_cut;
use cjin_rows::cut_count;
use std::borrow::Cow;

#[test]
fn keeps_whole_or_marks_the_missing_middle() {
    for (name, input, expected, borrowed) in [
        ("empty", String::new(), String::new(), true),
        ("limit", "é".repeat(65_536), "é".repeat(65_536), true),
        ("one over", "x".repeat(65_537),
            format!("{}\n[jin: 1 characters cut]\n{}", "x".repeat(32_768), "x".repeat(32_768)), false),
        ("multibyte", format!("{}中é{}", "界".repeat(32_768), "文".repeat(32_768)),
            format!("{}\n[jin: 2 characters cut]\n{}", "界".repeat(32_768), "文".repeat(32_768)), false),
    ] {
        let actual = output_cut(&input);
        assert_eq!(matches!(actual, Cow::Borrowed(_)), borrowed, "{name}");
        assert!(actual == expected, "{name}");
    }
    let wide_head = "é".repeat(32_768);
    let wide_tail = "界".repeat(32_768);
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
