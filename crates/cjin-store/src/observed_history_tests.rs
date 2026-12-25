// codechi:test zut
use crate::{observed_history, MissingHistory, Observation, Observed, RecordTime::At};

#[test]
fn history_by_input_and_record_damage() {
    let older = || Observation { time: At(10), id: "older".into(), outcome: "pass".into(), cjin: None };
    let newer = || Observation { time: At(20), id: "newer".into(), outcome: "fail".into(), cjin: None };
    let damaged = || (At(20), "newer".into(), "unknown outcome".into());
    for (label, unread, readable, lost, expected) in [
        ("intact", vec![], vec![newer(), older()], false, Observed::Read(vec![older(), newer()])),
        ("record", vec![damaged()], vec![older()], false, Observed::Missing(MissingHistory {
            unread: vec![("newer".into(), "unknown outcome".into())],
            readable: vec![older()],
        })),
        ("inputs", vec![], vec![newer(), older()], true, Observed::Missing(MissingHistory {
            unread: vec![("older".into(), "unreadable inputs".into()), ("newer".into(), "unreadable inputs".into())],
            readable: vec![],
        })),
        ("both", vec![damaged()], vec![older()], true, Observed::Missing(MissingHistory {
            unread: vec![("older".into(), "unreadable inputs".into()), ("newer".into(), "unknown outcome".into())],
            readable: vec![],
        })),
    ] {
        assert_eq!(observed_history(unread, readable, lost), expected, "{label}");
    }
}
