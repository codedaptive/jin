use super::rfc3339_utc;

#[test]
fn milliseconds_become_rfc3339_utc_seconds() {
    let rows: [(u64, &str); 6] = [
        (0, "1970-01-01T00:00:00Z"),
        (999, "1970-01-01T00:00:00Z"),
        (1_709_210_096_000, "2024-02-29T12:34:56Z"),
        (1_796_979_907_999, "2026-12-11T09:05:07Z"),
        (4_107_542_400_000, "2100-03-01T00:00:00Z"),
        (946_684_799_000, "1999-12-31T23:59:59Z"),
    ];
    for (ms, expected) in rows {
        assert_eq!(rfc3339_utc(ms), expected, "ms {ms}");
    }
}
