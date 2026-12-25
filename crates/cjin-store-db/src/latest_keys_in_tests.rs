// codechi:test zut
use super::consider;

#[test]
fn older_rows_cannot_break_a_tie_or_displace_a_newer_key() {
    let mut best = (None, Vec::new());
    for (time, key, expected) in [
        (0, "first", vec!["first"]),
        (0, "second", vec!["first", "second"]),
        (-1, "older", vec!["first", "second"]),
        (1, "third", vec!["third"]),
        (0, "last", vec!["third"]),
    ] {
        consider(&mut best, cjin_store::RecordTime::At(time), || key.into());
        assert_eq!(best.1, expected, "{key}");
    }
}
