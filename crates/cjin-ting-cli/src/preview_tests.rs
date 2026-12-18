// codechi:test zut
use crate::preview::preview;

#[test]
fn trimmed_utf8_preview() {
    for (input, expected) in [
        ("x".repeat(201), "x".repeat(200)),
        (format!("{}é", "x".repeat(199)), "x".repeat(199)),
        (" \tbusy\n ".to_string(), "busy".to_string()),
    ] {
        assert_eq!(preview(&input), expected, "{input:?}");
    }
}
