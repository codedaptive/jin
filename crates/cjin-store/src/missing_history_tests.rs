// codechi:test zut
use crate::{clearing, MissingHistory, Observation, Observed, RecordTime};

#[test]
fn missing_history_checks_only_decoded_records() {
    let record = |id: &str, time| Observation {
        id: id.into(), time: RecordTime::At(time), outcome: "pass".into(), cjin: None,
    };
    let seen = Observed::Missing(MissingHistory {
        unread: vec![("damaged".into(), "unreadable time".into())],
        readable: vec![record("first", 10), record("second", 20), record("bad output", 30)],
    });
    let rows = clearing(&seen, false, |id| match id {
        "damaged" => panic!("undecodable record"),
        "bad output" => Err("not text"),
        _ => Ok(Some(String::new())),
    }).unwrap();
    assert_eq!(rows.iter().map(|r| r.id.as_str()).collect::<Vec<_>>(), ["first", "second"]);
}
