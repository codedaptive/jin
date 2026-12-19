// codechi:test zut
use crate::declared_level::declared_level;

#[test]
fn only_header_declarations_supply_a_level() {
    for (text, level) in [
        ("# codechi:test zut\npass", Some("zut")),
        ("\n// header\n//codechi:test rit\r\n", Some("rit")),
        ("# codechi:test custom", Some("custom")),
        ("# codechi:test zut zit", None),
        ("pass\n# codechi:test zut", None),
        ("# codechi:test", None),
    ] {
        assert_eq!(declared_level(text.as_bytes()).as_deref(), level, "{text}");
    }
}
