// codechi:test zut
use super::utc_millis::utc_millis;

#[test]
fn utc_millis_formats_utc_with_milliseconds() {
    for (name, millis, expected) in [
        ("epoch", 0, "1970-01-01T00:00:00.000Z"),
        ("leap day", 951782400000, "2000-02-29T00:00:00.000Z"),
        ("year end", 1767225599999, "2025-12-31T23:59:59.999Z"),
        ("before epoch", -1, "1969-12-31T23:59:59.999Z"),
    ] {
        assert_eq!(utc_millis(millis), expected, "{name}");
    }
}
