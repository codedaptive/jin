// codechi:test zut
use super::recorded_parts;
use crate::{DamagedRecord, Observation, RecordTime, Recorded};

fn row(id: &str, time: i64) -> Observation {
    Observation { id: id.into(), outcome: "pass".into(), time: RecordTime::At(time), cjin: None, reason: None, duration_ms: None }
}

fn read(id: &str, time: i64) -> Recorded {
    Recorded::Read(row(id, time))
}

fn damaged(id: &str, time: i64, reason: &str) -> Recorded {
    Recorded::Damaged(DamagedRecord { id: id.into(), time: RecordTime::At(time), reason: reason.into() })
}

fn pair(id: &str, reason: &str) -> (String, String) {
    (id.into(), reason.into())
}

#[test]
fn splits_a_history_in_its_order() {
    let cases = [
        ("empty", vec![], (vec![], vec![])),
        ("only reads", vec![read("b", 2), read("a", 1)], (vec![row("b", 2), row("a", 1)], vec![])),
        (
            "only damaged",
            vec![damaged("y", 4, "cut short"), damaged("x", 3, "bad outcome")],
            (vec![], vec![pair("y", "cut short"), pair("x", "bad outcome")]),
        ),
        (
            "mixed",
            vec![read("b", 1), damaged("y", 4, "cut short"), read("a", 3), damaged("x", 2, "bad outcome")],
            (vec![row("b", 1), row("a", 3)], vec![pair("y", "cut short"), pair("x", "bad outcome")]),
        ),
    ];
    let wrong: Vec<_> = cases.into_iter()
        .map(|(name, history, expected)| (name, recorded_parts(&history), expected))
        .filter(|(_, found, expected)| found != expected).collect();
    assert!(wrong.is_empty(), "(case, found, expected): {wrong:#?}");
}
