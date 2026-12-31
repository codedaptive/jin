// codechi:test zut
use crate::cache_name;

#[test]
fn cache_name_is_40_or_64_lowercase_hex() {
    for (row, name, expected) in [
        ("40 hex", "0123456789abcdef0123456789abcdef01234567".to_string(), true),
        ("64 hex", "09af".repeat(16), true),
        ("empty", String::new(), false),
        ("39 hex", "a".repeat(39), false),
        ("41 hex", "a".repeat(41), false),
        ("63 hex", "a".repeat(63), false),
        ("65 hex", "a".repeat(65), false),
        ("uppercase", "A".repeat(40), false),
        ("past f", format!("{}g", "a".repeat(39)), false),
        ("hyphen", format!("{}-", "a".repeat(63)), false),
        ("40 bytes, not ascii", "\u{e9}".repeat(20), false),
    ] {
        assert_eq!(cache_name(&name), expected, "{row}");
    }
}
