use super::{unix_from_rfc3339, utc_rfc3339};

#[test]
fn wo_cli_67_unix_from_rfc3339() {
    for (text, expected) in [
        ("1970-01-01T00:00:00Z", Some(0)),
        ("2000-02-29T00:00:00Z", Some(951_782_400)),
        ("2026-12-02T10:00:00Z", Some(1_796_205_600)),
        ("1969-12-31T23:59:59Z", None),
        ("2026-13-02T10:00:00Z", None),
        ("2026-12-02T24:00:00Z", None),
        ("2026-12-02 10:00:00Z", None),
        ("2026-12-02T10:00:00+00:00", None),
    ] {
        assert_eq!(unix_from_rfc3339(text), expected, "{text}");
    }
    for seconds in (0..5_000_000_000_u64).step_by(12_345_679) {
        assert_eq!(unix_from_rfc3339(&utc_rfc3339(seconds)), Some(seconds), "{seconds}");
    }
}
