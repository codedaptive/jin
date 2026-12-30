// codechi:test zut
use super::time_ordered;
use cjin_store::{Observation, RecordTime::{At, Unreadable}};

#[test]
fn orders_by_time_preserving_ties() {
    for (first, second, expected) in [
        (At(9), At(2), ["a", "z"]),
        (Unreadable, At(5), ["a", "z"]),
        (At(4), At(4), ["z", "a"]),
    ] {
        let records = [("z", first), ("a", second)].map(|(id, time)| Observation {
            time, id: id.into(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: None,
        });
        let ordered = time_ordered(records.iter().collect());
        assert_eq!(ordered.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), expected, "{first:?} {second:?}");
    }
}
