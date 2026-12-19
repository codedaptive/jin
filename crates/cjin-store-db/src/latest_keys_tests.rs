// codechi:test zut
use super::consider;

#[test]
fn older_rows_cannot_break_a_tie_or_displace_a_newer_key() {
    let mut best = (None, None);
    for (time, key, expected) in [
        (0, "first", Some("first")),
        (0, "second", None),
        (-1, "older", None),
        (1, "third", Some("third")),
        (0, "last", Some("third")),
    ] {
        consider(&mut best, time, || key.into());
        assert_eq!(best.1.as_deref(), expected, "{key}");
    }
}
