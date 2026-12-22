use super::is_cut;

#[test]
fn recognizes_the_marker_at_the_character_boundary() {
    let head = "x".repeat(32_768);
    let marker = "\n[jin: 5 characters cut]\ntail";
    for (name, text, expected) in [
        ("at boundary", format!("{head}{marker}"), true),
        ("late", format!("{head}x{marker}"), false),
        ("no digits", format!("{head}\n[jin:  characters cut]\ntail"), false),
        ("short", "short".into(), false),
        ("multibyte", format!("{}{marker}", "é".repeat(32_768)), true),
    ] {
        assert_eq!(is_cut(&text), expected, "{name}");
    }
}
