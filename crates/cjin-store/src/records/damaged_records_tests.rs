// codechi:test zut
use super::damaged_records;
use crate::{DamagedRecord, Observation, RecordTime::At, Recorded};

#[test]
fn newest_damaged_first() {
    let read = |id: &str, time| Recorded::Read(Observation {
        time: At(time), id: id.into(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: None,
    });
    let older = DamagedRecord { time: At(1), id: "1".into(), reason: "not text".into() };
    let newer = DamagedRecord { time: At(3), id: "3".into(), reason: "unknown word".into() };
    for (name, records, expected) in [
        ("empty", vec![], vec![]),
        ("none", vec![read("1", 1), read("2", 2)], vec![]),
        (
            "two with a read between",
            vec![Recorded::Damaged(older.clone()), read("2", 2), Recorded::Damaged(newer.clone())],
            vec![&newer, &older],
        ),
    ] {
        assert_eq!(damaged_records(&records), expected, "{name}");
    }
}
