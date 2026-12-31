// codechi:test zut
use super::*;

#[test]
fn record_times_order_readable_values_before_unreadable() {
    use RecordTime::{At, Unreadable};
    for (case, mut input, expected) in [
        ("readable values", vec![At(6), At(5)], vec![At(5), At(6)]),
        ("maximum before unreadable", vec![Unreadable, At(i64::MAX)], vec![At(i64::MAX), Unreadable]),
        ("minimum before unreadable", vec![Unreadable, At(i64::MIN)], vec![At(i64::MIN), Unreadable]),
        ("unreadable equal", vec![Unreadable, Unreadable], vec![Unreadable, Unreadable]),
        ("mixed", vec![Unreadable, At(6), At(i64::MIN), At(5), At(i64::MAX)], vec![At(i64::MIN), At(5), At(6), At(i64::MAX), Unreadable]),
    ] {
        input.sort();
        assert_eq!(input, expected, "{case}");
    }
    assert_eq!(Unreadable.cmp(&Unreadable), std::cmp::Ordering::Equal, "unreadable equal comparison");
}
