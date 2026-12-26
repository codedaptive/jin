// codechi:test zut
use super::read_observations;
use cjin_store::{MissingHistory, Observation, Observed, RecordTime, StoredObservation, StoredOutcome};

#[test]
fn only_records_strictly_newer_than_the_keys_last_damage_may_answer() {
    let row = |time| Observation {
        time: RecordTime::At(time), id: time.to_string(), outcome: "fail".into(), cjin: None,
    };
    let rows = vec![row(1), row(2), row(3)];
    let missing = Observed::Missing(MissingHistory {
        unread: vec![("a".into(), "bad".into()), ("b".into(), "bad".into())],
        readable: rows.clone(),
    });
    let gone = Observed::Missing(MissingHistory {
        unread: vec![("gone".into(), "bad".into())], readable: rows.clone(),
    });
    let record = |id: &str| Ok((id != "gone").then(|| StoredObservation {
        id: id.into(), test: "t".into(), key: "k".into(), outcome: StoredOutcome::Damaged("bad".into()),
        time: RecordTime::At(if id == "a" { 2 } else { 1 }),
    }));
    for (observed, expected) in [
        (Some(Observed::Read(rows.clone())), rows.clone()),
        (Some(gone), rows),
        (Some(missing), vec![row(3)]),
        (None, vec![]),
    ] {
        assert_eq!(read_observations(observed.as_ref(), record), Ok(expected.iter().collect()), "{observed:?}");
    }
}
