// codechi:test zut
use super::answering;
use crate::{DamagedRecord, Observation, RecordTime, Recorded};

#[test]
fn answering_rows() {
    let read = |id: &str, time| Recorded::Read(Observation {
        id: id.into(), time, outcome: "pass".into(), cjin: None, reason: None, duration_ms: None,
    });
    let damaged = |id: &str, time| Recorded::Damaged(DamagedRecord {
        id: id.into(), time, reason: "damaged".into(),
    });
    for (name, records, cut, ids) in [
        ("no damage", vec![read("a", RecordTime::At(1)), read("b", RecordTime::At(2))], None, vec!["a", "b"]),
        ("older damage", vec![read("a", RecordTime::At(1)), damaged("d", RecordTime::At(2)), read("b", RecordTime::At(3))], Some(RecordTime::At(2)), vec!["b"]),
        ("tied damage", vec![read("a", RecordTime::At(1)), damaged("d", RecordTime::At(1))], Some(RecordTime::At(1)), vec![]),
        ("unreadable damage time", vec![read("a", RecordTime::At(1)), damaged("d", RecordTime::Unreadable)], Some(RecordTime::Unreadable), vec![]),
        ("only damage", vec![damaged("d", RecordTime::At(1))], Some(RecordTime::At(1)), vec![]),
        ("two damaged", vec![read("a", RecordTime::At(1)), damaged("x", RecordTime::At(2)), read("b", RecordTime::At(3)), damaged("y", RecordTime::At(4)), read("c", RecordTime::At(5))], Some(RecordTime::At(4)), vec!["c"]),
    ] {
        let (actual_cut, actual) = answering(&records);
        assert_eq!(actual_cut, cut, "{name}");
        assert_eq!(actual.iter().map(|row| row.id.as_str()).collect::<Vec<_>>(), ids, "{name}");
    }
}
