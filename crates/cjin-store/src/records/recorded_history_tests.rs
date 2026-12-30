// codechi:test zut
use super::recorded_history;
use crate::RecordTime::{self, At, Unreadable};
use crate::{DamagedRecord, Observation, Recorded};

#[test]
fn history_by_input_and_record_damage() {
    let seen = |id: &str, time| Observation {
        time: At(time), id: id.into(), outcome: "pass".into(), cjin: None, reason: None, duration_ms: None,
    };
    let bad = |id: &str, time: RecordTime, reason: &str| DamagedRecord { time, id: id.into(), reason: reason.into() };
    let read = |id: &str, time| Recorded::Read(seen(id, time));
    let damaged = |id: &str, time, reason: &str| Recorded::Damaged(bad(id, time, reason));
    for (label, unread, readable, lost, expected) in [
        ("empty", vec![], vec![], true, vec![]),
        ("intact", vec![], vec![seen("newer", 20), seen("older", 10)], false,
            vec![read("older", 10), read("newer", 20)]),
        ("record", vec![bad("newer", At(20), "unknown outcome")], vec![seen("older", 10)], false,
            vec![read("older", 10), damaged("newer", At(20), "unknown outcome")]),
        ("older record", vec![bad("older", At(10), "unknown outcome")], vec![seen("newer", 20)], false,
            vec![damaged("older", At(10), "unknown outcome"), read("newer", 20)]),
        ("inputs", vec![], vec![seen("newer", 20), seen("older", 10)], true,
            vec![damaged("older", At(10), "unreadable inputs"), damaged("newer", At(20), "unreadable inputs")]),
        ("both", vec![bad("newer", At(20), "unknown outcome")], vec![seen("older", 10)], true,
            vec![damaged("older", At(10), "unreadable inputs"), damaged("newer", At(20), "unknown outcome")]),
        ("equal time", vec![bad("b", At(10), "bad"), bad("a", At(10), "bad")], vec![seen("z", 10), seen("y", 10)], false,
            vec![read("y", 10), read("z", 10), damaged("a", At(10), "bad"), damaged("b", At(10), "bad")]),
        ("unreadable time", vec![bad("a", Unreadable, "unreadable time")], vec![seen("z", i64::MAX)], false,
            vec![read("z", i64::MAX), damaged("a", Unreadable, "unreadable time")]),
    ] {
        assert_eq!(recorded_history(unread, readable, lost), expected, "{label}");
    }
}
