// codechi:test zut
use super::output_cut;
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
}
