use std::cmp::Ordering;

use crate::receipt::Verdict;

use super::{fixture_stored, started_order};

const LINUX: &str = "linux-x86_64";

#[test]
fn started_order_is_by_start_time_then_id() {
    let rows = [
        ("later start", ("a1", 20), ("b2", 10), Ordering::Greater),
        ("earlier start", ("b2", 10), ("a1", 20), Ordering::Less),
        ("same start, larger id", ("b2", 10), ("a1", 10), Ordering::Greater),
        ("same start, same id", ("a1", 10), ("a1", 10), Ordering::Equal),
    ];
    for (name, (a_id, a_ms), (b_id, b_ms), expected) in rows {
        let a = fixture_stored(a_id, LINUX, a_ms, Verdict::Proven);
        let b = fixture_stored(b_id, LINUX, b_ms, Verdict::Broken);
        assert_eq!(started_order(&a, &b), expected, "{name}");
    }
}
