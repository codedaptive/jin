use super::utc_text;

#[test]
fn utc_text_rows() {
    for (seconds, expected) in [
        (0, "1970-01-01T00:00:00Z"),
        (951782400, "2000-02-29T00:00:00Z"),
        (1797616800, "2026-12-18T18:00:00Z"),
    ] {
        assert_eq!(utc_text(seconds), expected, "{seconds}");
    }
}
