// codechi:test zut
use super::cut_count;
use crate::output_cut;

#[test]
fn cut_count_reads_only_a_marker_at_the_character_boundary() {
    let head = "x".repeat(32_768);
    let marker = "\n[jin: 5 characters cut]\ntail";
    for (name, text, expected) in [
        ("at boundary", format!("{head}{marker}"), Some(5)),
        ("late", format!("{head}x{marker}"), None),
        ("no digits", format!("{head}\n[jin:  characters cut]\ntail"), None),
        ("short", "short".into(), None),
        ("multibyte", format!("{}{marker}", "é".repeat(32_768)), Some(5)),
    ] {
        assert_eq!(cut_count(&text), expected, "{name}");
    }
    for (name, text, expected) in [
        ("short", "x".repeat(65_535), None),
        ("boundary", "x".repeat(65_536), None),
        ("cut", format!("{}abc{}", "é".repeat(32_768), "界".repeat(32_768)), Some(3)),
    ] {
        assert_eq!(cut_count(&output_cut(&text)), expected, "{name}");
    }
}
