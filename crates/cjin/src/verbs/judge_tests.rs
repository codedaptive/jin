// codechi:test zut
use super::judge::judge;
use cjin_store::{MissingHistory, Newest, Observation, Observed, RecordTime::At, Registrations, StoredObservation, StoredOutcome, Unusable};
use std::collections::HashMap;

#[test]
fn the_latest_unusable_keys_reason_joins_its_newest_own_record_or_stands_alone() {
    let older = Observation { time: At(10), id: "old".into(), outcome: "error".into(), cjin: None };
    let damaged = ("new".to_string(), "unknown outcome".to_string());
    for (mut unread, readable, lost, gone, expected) in [
        (vec![("old".into(), "unreadable inputs".into())], vec![], true, false, "unknown outcome; unreadable inputs"),
        (vec![], vec![], true, false, "unknown outcome; unreadable inputs"),
        (vec![], vec![], true, true, "unreadable inputs"),
        (vec![], vec![older.clone()], true, false, "unknown outcome; unreadable inputs; bad output"),
        (vec![], vec![older], false, false, "unknown outcome; bad output"),
    ] {
        unread.push(damaged.clone());
        let mut regs = Registrations::default();
        if lost {
            regs.missing.insert("t".into(), [("a".into(), "unreadable inputs".into())].into());
            regs.latest_key.insert("t".into(), Newest::Unusable("a".into()));
        }
        let rows = HashMap::from([
            (("t".into(), "a".into()), Observed::Missing(MissingHistory { unread, readable })),
            (("t".into(), "b".into()), Observed::Missing(MissingHistory { unread: vec![damaged.clone()], readable: vec![] })),
        ]);
        let result = judge("t", &regs, &rows, Default::default(), |_| Err("bad output".into()), |id| {
            Ok((!gone).then(|| StoredObservation {
                id: id.into(), test: "t".into(), key: "a".into(), time: At(if id == "old" { 10 } else { 20 }),
                outcome: StoredOutcome::Damaged("broken".into()),
            }))
        }).unwrap();
        assert_eq!(result.unreadable, [("a".into(), expected.into())].into(), "{expected}");
    }
}

#[test]
fn a_registration_reason_joins_a_shared_record_under_the_first_key() {
    let mut regs = Registrations::default();
    regs.missing.insert("t".into(), [("b".into(), "unreadable inputs".into())].into());
    regs.latest_key.insert("t".into(), Newest::Unusable("b".into()));
    let shared = ("shared".to_string(), "unknown outcome".to_string());
    let rows = HashMap::from([
        (("t".into(), "a".into()), Observed::Missing(MissingHistory { unread: vec![shared.clone()], readable: vec![] })),
        (("t".into(), "b".into()), Observed::Missing(MissingHistory { unread: vec![shared], readable: vec![] })),
    ]);
    let result = judge("t", &regs, &rows, Default::default(), |_| Ok(Some("output".into())), |id| {
        Ok(Some(StoredObservation {
            id: id.into(), test: "t".into(), key: "b".into(), time: At(20),
            outcome: StoredOutcome::Damaged("unknown outcome".into()),
        }))
    }).unwrap();
    assert_eq!(result.unreadable, [("a".into(), "unknown outcome; unreadable inputs".into())].into());
}

#[test]
fn a_store_fault_stops_judgment() {
    let history = MissingHistory {
        unread: vec![("bad".into(), "unknown outcome".into())],
        readable: vec![Observation { time: At(1), id: "old".into(), outcome: "error".into(), cjin: None }],
    };
    let rows = HashMap::from([(("t".into(), "a".into()), Observed::Missing(history))]);
    for output in [true, false] {
        let error = Unusable::new("fault").to_string();
        let result = judge("t", &Registrations::default(), &rows, Default::default(),
            |_| if output { Err(error.clone()) } else { Ok(None) },
            |_| if output { Ok(None) } else { Err(error.clone()) });
        assert_eq!(result.err(), Some("store unusable for this call: fault".into()));
    }
}
