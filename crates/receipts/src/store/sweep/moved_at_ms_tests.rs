use super::moved_at_ms;

#[test]
fn moved_at_ms_reads_millis_or_millis_dash_n_only() {
    let rows: [(&str, Option<u64>); 11] = [
        ("1700000000000", Some(1_700_000_000_000)),
        ("1700000000000-2", Some(1_700_000_000_000)),
        ("", None),
        ("-1", None),
        ("17-", None),
        ("+17", None),
        ("17-+1", None),
        ("abc", None),
        ("17-1-2", None),
        ("99999999999999999999999", None),
        ("0", Some(0)),
    ];
    for (name, expected) in rows {
        assert_eq!(moved_at_ms(name), expected, "{name:?}");
    }
}
